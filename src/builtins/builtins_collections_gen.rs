// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-collections-gen.cc, src/builtins/builtins-collections-gen.h

use crate::lib::source_location::source_location_impl;
use rt::{Place as _, Text as _};
#[cfg(feature = "builtins")]
use crate::gen_::torque_generated::csa_types::{
    TorqueStructIteratorRecord, TorqueStructKeyIndexPair, TorqueStructKeyValueIndexTuple, TorqueStructKeyValuePair,
    TorqueStructOrderedHashSetIndexPair,
};
#[cfg(feature = "builtins")]
use crate::lib::functional::{__policy_func_112, function_33, function_38, function_39};
#[cfg(feature = "builtins")]
use crate::lib::tuple::TupleJSAnyIntPtrT;
#[cfg(feature = "builtins")]
use crate::lib::type_traits::CallWithTable;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_iterator_gen::IteratorBuiltinsAssembler;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1006_VALUE, SOURCE_LOCATION_IMPL_1012_VALUE, SOURCE_LOCATION_IMPL_1017_VALUE,
    SOURCE_LOCATION_IMPL_1022_VALUE, SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_1054_VALUE,
    SOURCE_LOCATION_IMPL_1066_VALUE, SOURCE_LOCATION_IMPL_1073_VALUE, SOURCE_LOCATION_IMPL_1086_VALUE,
    SOURCE_LOCATION_IMPL_1095_VALUE, SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_1170_VALUE,
    SOURCE_LOCATION_IMPL_1176_VALUE, SOURCE_LOCATION_IMPL_1180_VALUE, SOURCE_LOCATION_IMPL_1184_VALUE,
    SOURCE_LOCATION_IMPL_119_VALUE, SOURCE_LOCATION_IMPL_1200_VALUE, SOURCE_LOCATION_IMPL_1218_VALUE,
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_1236_VALUE, SOURCE_LOCATION_IMPL_1248_VALUE,
    SOURCE_LOCATION_IMPL_1285_VALUE, SOURCE_LOCATION_IMPL_1299_VALUE, SOURCE_LOCATION_IMPL_130_VALUE,
    SOURCE_LOCATION_IMPL_1313_VALUE, SOURCE_LOCATION_IMPL_131_VALUE, SOURCE_LOCATION_IMPL_1321_VALUE,
    SOURCE_LOCATION_IMPL_132_VALUE, SOURCE_LOCATION_IMPL_1352_VALUE, SOURCE_LOCATION_IMPL_1355_VALUE,
    SOURCE_LOCATION_IMPL_1366_VALUE, SOURCE_LOCATION_IMPL_1367_VALUE, SOURCE_LOCATION_IMPL_1372_VALUE,
    SOURCE_LOCATION_IMPL_140_VALUE, SOURCE_LOCATION_IMPL_1410_VALUE, SOURCE_LOCATION_IMPL_1455_VALUE,
    SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_1481_VALUE, SOURCE_LOCATION_IMPL_1487_VALUE,
    SOURCE_LOCATION_IMPL_1497_VALUE, SOURCE_LOCATION_IMPL_1518_VALUE, SOURCE_LOCATION_IMPL_1520_VALUE,
    SOURCE_LOCATION_IMPL_1522_VALUE, SOURCE_LOCATION_IMPL_1524_VALUE, SOURCE_LOCATION_IMPL_1536_VALUE,
    SOURCE_LOCATION_IMPL_1539_VALUE, SOURCE_LOCATION_IMPL_1544_VALUE, SOURCE_LOCATION_IMPL_1569_VALUE,
    SOURCE_LOCATION_IMPL_1570_VALUE, SOURCE_LOCATION_IMPL_1599_VALUE, SOURCE_LOCATION_IMPL_1621_VALUE,
    SOURCE_LOCATION_IMPL_1624_VALUE, SOURCE_LOCATION_IMPL_1627_VALUE, SOURCE_LOCATION_IMPL_1639_VALUE,
    SOURCE_LOCATION_IMPL_163_VALUE, SOURCE_LOCATION_IMPL_1663_VALUE, SOURCE_LOCATION_IMPL_1670_VALUE,
    SOURCE_LOCATION_IMPL_1705_VALUE, SOURCE_LOCATION_IMPL_1728_VALUE, SOURCE_LOCATION_IMPL_1729_VALUE,
    SOURCE_LOCATION_IMPL_1755_VALUE, SOURCE_LOCATION_IMPL_1764_VALUE, SOURCE_LOCATION_IMPL_1765_VALUE,
    SOURCE_LOCATION_IMPL_1796_VALUE, SOURCE_LOCATION_IMPL_1798_VALUE, SOURCE_LOCATION_IMPL_1817_VALUE,
    SOURCE_LOCATION_IMPL_1828_VALUE, SOURCE_LOCATION_IMPL_1876_VALUE, SOURCE_LOCATION_IMPL_1912_VALUE,
    SOURCE_LOCATION_IMPL_1915_VALUE, SOURCE_LOCATION_IMPL_1932_VALUE, SOURCE_LOCATION_IMPL_1938_VALUE,
    SOURCE_LOCATION_IMPL_1961_VALUE, SOURCE_LOCATION_IMPL_1970_VALUE, SOURCE_LOCATION_IMPL_197_VALUE,
    SOURCE_LOCATION_IMPL_1980_VALUE, SOURCE_LOCATION_IMPL_1985_VALUE, SOURCE_LOCATION_IMPL_2003_VALUE,
    SOURCE_LOCATION_IMPL_2027_VALUE, SOURCE_LOCATION_IMPL_2049_VALUE, SOURCE_LOCATION_IMPL_204_VALUE,
    SOURCE_LOCATION_IMPL_2053_VALUE, SOURCE_LOCATION_IMPL_2055_VALUE, SOURCE_LOCATION_IMPL_219_VALUE,
    SOURCE_LOCATION_IMPL_228_VALUE, SOURCE_LOCATION_IMPL_250_VALUE, SOURCE_LOCATION_IMPL_253_VALUE,
    SOURCE_LOCATION_IMPL_262_VALUE, SOURCE_LOCATION_IMPL_271_VALUE, SOURCE_LOCATION_IMPL_309_VALUE,
    SOURCE_LOCATION_IMPL_320_VALUE, SOURCE_LOCATION_IMPL_344_VALUE, SOURCE_LOCATION_IMPL_354_VALUE,
    SOURCE_LOCATION_IMPL_359_VALUE, SOURCE_LOCATION_IMPL_364_VALUE, SOURCE_LOCATION_IMPL_372_VALUE,
    SOURCE_LOCATION_IMPL_41_VALUE, SOURCE_LOCATION_IMPL_424_VALUE, SOURCE_LOCATION_IMPL_428_VALUE,
    SOURCE_LOCATION_IMPL_447_VALUE, SOURCE_LOCATION_IMPL_462_VALUE, SOURCE_LOCATION_IMPL_474_VALUE,
    SOURCE_LOCATION_IMPL_522_VALUE, SOURCE_LOCATION_IMPL_548_VALUE, SOURCE_LOCATION_IMPL_566_VALUE,
    SOURCE_LOCATION_IMPL_574_VALUE, SOURCE_LOCATION_IMPL_57_VALUE, SOURCE_LOCATION_IMPL_581_VALUE,
    SOURCE_LOCATION_IMPL_58_VALUE, SOURCE_LOCATION_IMPL_59_VALUE, SOURCE_LOCATION_IMPL_60_VALUE,
    SOURCE_LOCATION_IMPL_613_VALUE, SOURCE_LOCATION_IMPL_639_VALUE, SOURCE_LOCATION_IMPL_646_VALUE,
    SOURCE_LOCATION_IMPL_692_VALUE, SOURCE_LOCATION_IMPL_699_VALUE, SOURCE_LOCATION_IMPL_71_VALUE,
    SOURCE_LOCATION_IMPL_732_VALUE, SOURCE_LOCATION_IMPL_740_VALUE, SOURCE_LOCATION_IMPL_762_VALUE,
    SOURCE_LOCATION_IMPL_763_VALUE, SOURCE_LOCATION_IMPL_77_VALUE, SOURCE_LOCATION_IMPL_845_VALUE,
    SOURCE_LOCATION_IMPL_846_VALUE, SOURCE_LOCATION_IMPL_848_VALUE, SOURCE_LOCATION_IMPL_856_VALUE,
    SOURCE_LOCATION_IMPL_866_VALUE, SOURCE_LOCATION_IMPL_868_VALUE, SOURCE_LOCATION_IMPL_889_VALUE,
    SOURCE_LOCATION_IMPL_895_VALUE, SOURCE_LOCATION_IMPL_908_VALUE, SOURCE_LOCATION_IMPL_911_VALUE,
    SOURCE_LOCATION_IMPL_912_VALUE, SOURCE_LOCATION_IMPL_923_VALUE, SOURCE_LOCATION_IMPL_952_VALUE,
    SOURCE_LOCATION_IMPL_977_VALUE, SOURCE_LOCATION_IMPL_999_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER,
    PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP, PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, PrototypeCheckAssembler, SlackTrackingMode,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_23, ArrayIncludesHoleyDoublesDescriptorParameterIndices_50,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_51, ArrayIncludesHoleyDoublesDescriptorParameterIndices_52,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_53, ArrayIncludesHoleyDoublesDescriptorParameterIndices_55,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_63, ArrayIncludesHoleyDoublesDescriptorParameterIndices_65,
};
#[cfg(not(feature = "libv8.so"))]
use crate::instance_types;
#[cfg(not(feature = "libv8.so"))]
use crate::builtin_definitions::builtin;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{ConstructTestBodyClosure, __policy_storage, function, function_3, function_5, function_7};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, optional_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{tie_with_2_args, tie_with_3_args};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{make_pair, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bit_field::BitField;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::hashing::{RAPIDHASH_SECRET1, RAPIDHASH_SECRET2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::unreachable;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::New;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::Vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins::Generate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_array_gen::Parameter;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{AllocationFlag, DescriptorIndexNameValue, IndexAdvanceMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineType;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, MachineRepresentationOf, MachineTypeOfSmi, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_STRING, TNode, Uint32T, Word32T, Word64T,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{BranchHint, GotoHint, IterationKind, SMI_HASH_MASK, TAGGED_SIZE};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::message_template::MessageTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast, cast_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::protectors::Protectors;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::Handle_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_chunk::MemoryChunkFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bigint::BigInt;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::{ArrayList, ELEMENT_SIZE, FixedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_KEY_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTableBase,
    ObjectHashTableShapeBase,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hole::TheHole;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::instance_type::THIN_STRING_TAG_BIT;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_collection::{
    JSCollection, JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::{Name, Symbol};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{HASH_BITS, Object, WriteBarrierMode};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::{Boolean, True, Undefined};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::ordered_hash_table::{
    CLEARED_TABLE_SENTINEL, INITIAL_CAPACITY, LOAD_FACTOR, NOT_FOUND, OrderedHashMap, OrderedHashSet, OrderedHashTable,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{InternalizedString, String, ThinString};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string_table::ShortStringCache;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::struct_::Tuple2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::ReadOnly;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Union4, UnionStringArrayList};
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::RootIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::runtime::runtime::FunctionId;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(not(feature = "libv8.so"))]
use rt::{Ptr, offset_of};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_property_cell_heap_object};

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler {
    pub vptr: Ptr<rt::Table>,
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(BaseCollectionsAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BaseCollectionsAssemblerVariant {
    Map,
    Set,
    WeakMap,
    WeakSet,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(BASE_COLLECTIONS_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerVariant {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::WeakSet as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    #[inline(always)]
    pub unsafe fn get_entries_if_fast_collection_or_iterable(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: Ptr<TypedCodeAssemblerVariable<HeapObject>>,
        var_number_of_elements: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_not_fast_collection: Ptr<CodeAssemblerLabel>,
    ) {
        ((*self.p().cast::<Ptr<BaseCollectionsAssemblerVtable>>()).get_entries_if_fast_collection_or_iterable)(
            self.p().raw(),
            variant as u32,
            rt::same_bytes(initial_entries),
            rt::same_bytes(context),
            var_entries_table.raw(),
            var_number_of_elements.raw(),
            if_not_fast_collection.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn add_constructor_entries_from_fast_collection(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        ((*self.p().cast::<Ptr<BaseCollectionsAssemblerVtable>>()).add_constructor_entries_from_fast_collection)(
            self.p().raw(),
            variant as u32,
            rt::same_bytes(collection),
            rt::same_bytes(source_table),
        )
    }

    /// Allocates the backing store for a collection.
    #[inline(always)]
    pub unsafe fn allocate_table(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        ((*self.p().cast::<Ptr<BaseCollectionsAssemblerVtable>>()).allocate_table)(
            self.p().raw(),
            variant as u32,
            rt::same_bytes(at_least_space_for),
        )
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerVtable {
    pub destroy: unsafe fn(*mut BaseCollectionsAssembler),
    pub delete: unsafe fn(*mut BaseCollectionsAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut BaseCollectionsAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut BaseCollectionsAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut BaseCollectionsAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
pub static BASE_COLLECTIONS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<BaseCollectionsAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BaseCollectionsAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| rt::pure_virtual(),
            allocate_table: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler {
    pub base: BaseCollectionsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(CollectionsBuiltinsAssembler, base: BaseCollectionsAssembler);

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { BaseCollectionsAssembler::destroy(self); }
}

/// Add: with a string that isn't found, {key} is the internalized string.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TableLookupMode {
    Find,
    Add,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        BaseCollectionsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE));
    }

    /// Methods after this point should really be protected but are exposed for
    /// Torque.
    #[inline]
    pub unsafe fn unsafe_store_value_in_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        self.store_value_in_ordered_hash_map_entry(table, value, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn add_new_to_ordered_hash_set(
        &self,
        table: TNode<OrderedHashSet>,
        key: TNode<JSAny>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
    ) {
        rt::scoped!(
            function_39,
            store_at_new_entry =
                rt::function!(move |table: *mut TNode<OrderedHashSet>, entry_start: *mut TNode<IntPtrT>| {
                    let table = *table;
                    let entry_start = *entry_start;
                    self.unsafe_store_key_in_ordered_hash_set_entry(table, TNode::from_t_node_js_any(key), entry_start);
                })
        );
        self.add_new_to_ordered_hash_table(table, key, number_of_buckets, occupancy, store_at_new_entry.p());
    }

    #[inline]
    pub unsafe fn unsafe_store_key_value_in_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        self.store_key_value_in_ordered_hash_map_entry(table, key, value, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn unsafe_store_key_in_ordered_hash_set_entry(
        &self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        self.store_key_in_ordered_hash_set_entry(table, key, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn unsafe_load_value_from_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
    ) -> TNode<UnionStringArrayList> {
        self.load_value_from_ordered_hash_map_entry(table, entry, CheckBounds::DebugOnly)
    }

    #[inline]
    pub unsafe fn unsafe_load_key_from_ordered_hash_table_entry<CollectionType: Copy, const N: i32>(
        &self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
    ) -> TNode<JSAny>
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        self.load_key_from_ordered_hash_table_entry::<_, N>(table, entry, CheckBounds::DebugOnly)
    }

    /// Builds code that finds OrderedHashTable entry for a key with hash code
    /// {hash} with using the comparison code generated by {key_compare}. The code
    /// jumps to {entry_found} if the key is found, or to {not_found} if the key
    /// was not found. In the {entry_found} branch, the variable
    /// entry_start_position will be bound to the index of the entry (relative to
    /// OrderedHashTable::kHashTableStartIndex).
    ///
    /// The {CollectionType} template parameter stands for the particular instance
    /// of OrderedHashTable, it should be OrderedHashMap or OrderedHashSet.
    pub unsafe fn find_ordered_hash_table_entry<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        hash: TNode<Uint32T>,
        key_compare: Ptr<function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>,
        entry_start_position: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        // Get the index of the bucket.
        let number_of_buckets = self.positive_smi_to_uint32(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                OrderedHashTable::<CollectionType, N>::number_of_buckets_index::<M>(),
                0
            ),
            Object,
            Smi
        ));
        let bucket = self.word32_and_uint32_t(hash, self.uint32_sub(number_of_buckets, self.uint32_constant(1)));
        let first_entry = self.smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                    self.change_uint32_to_word(TNode::from_t_node_uint32_t(bucket))
                )),
                <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                    .wrapping_mul(TAGGED_SIZE)
            ),
            Object,
            Smi
        ));
        let number_of_buckets_intptr = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(number_of_buckets)),
        ));
        // Walk the bucket chain.
        rt::object!(
            if_key_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let entry_start: TNode<IntPtrT>;
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(first_entry, self.base_code_assembler.p())
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[var_entry.cast(), entry_start_position.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                continue_next_entry =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto(loop_);
            self.bind(loop_);
            // If the entry index is the not-found sentinel, we are done.
            self.goto_if(
                TNode::from_t_node(self.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(var_entry.value()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(NOT_FOUND as isize)),
                )),
                not_found,
                GotoHint::None,
            );
            // Make sure the entry index is within range.
            // Compute the index of the entry relative to kHashTableStartIndex.
            entry_start = self.int_ptr_add(
                self.int_ptr_mul(var_entry.value(), self.int_ptr_constant(K as isize)),
                number_of_buckets_intptr,
            );
            // Load the key from the entry.
            let candidate_key = TNode::<Object>::from_t_node_js_any(
                self.unsafe_load_key_from_ordered_hash_table_entry::<_, N>(table, entry_start),
            );
            key_compare.call_object(candidate_key, if_key_found, continue_next_entry);
            self.bind(continue_next_entry);
            // Load the index of the next entry in the bucket chain.
            var_entry.assign(
                self.smi_untag(cast!(
                    self,
                    self.unsafe_load_fixed_array_element(
                        <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                        entry_start,
                        <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                            .wrapping_add(L)
                            .wrapping_mul(TAGGED_SIZE)
                    ),
                    Object,
                    Smi
                )),
            );
            self.goto(loop_);
        }
        self.bind(if_key_found);
        entry_start_position.assign(entry_start);
        self.goto(entry_found);
    }

    /// Specialization for Smi.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn find_ordered_hash_table_entry_for_smi_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        mut smi_key: TNode<Smi>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let key_untagged = self.smi_untag(smi_key);
        let hash = self.unsigned(self.compute_unseeded_hash(key_untagged));
        result.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(hash)),
        )));
        rt::object!(
            function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = <function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>::construct::<
                FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>,
            >(FindOrderedHashTableEntryForSmiKeyClosure::<CollectionType> {
                this_: self.p(),
                smi_key: smi_key.p(),
                _of: PhantomData
            })
        );
        self.find_ordered_hash_table_entry::<_, N, M, K, L>(table, hash, t, result, entry_found, not_found);
    }

    /// Specialization for string.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn find_ordered_hash_table_entry_for_string_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        mut key_tagged: TNode<String>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = self.load_name_hash_assume_computed(TNode::from_t_node_string(key_tagged));
        result.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(hash)),
        )));
        rt::object!(
            function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = <function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>::construct::<
                FindOrderedHashTableEntryForStringKeyClosure<CollectionType>,
            >(FindOrderedHashTableEntryForStringKeyClosure::<CollectionType> {
                this_: self.p(),
                key_tagged: key_tagged.p(),
                _of: PhantomData
            })
        );
        self.find_ordered_hash_table_entry::<_, N, M, K, L>(table, hash, t, result, entry_found, not_found);
    }

    pub unsafe fn find_ordered_hash_table_entry_for_heap_number_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        key_heap_number: TNode<HeapNumber>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = self.call_get_hash_raw(TNode::from_t_node_heap_number(key_heap_number));
        result.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(hash)),
        )));
        let key_float = self.load_heap_number_value(TNode::from_t_node_heap_number(key_heap_number));
        rt::object!(
            function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = <function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>::construct::<
                FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>,
            >(FindOrderedHashTableEntryForHeapNumberKeyClosure::<CollectionType> {
                this_: self.p(),
                key_float: key_float.p(),
                _of: PhantomData
            })
        );
        self.find_ordered_hash_table_entry::<_, N, M, K, L>(table, hash, t, result, entry_found, not_found);
    }

    pub unsafe fn find_ordered_hash_table_entry_for_bigint_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        mut key_big_int: TNode<BigInt>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = self.call_get_hash_raw(TNode::from_t_node_bigint(key_big_int));
        result.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(hash)),
        )));
        rt::object!(
            function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = <function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>::construct::<
                FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>,
            >(FindOrderedHashTableEntryForBigIntKeyClosure::<CollectionType> {
                this_: self.p(),
                key_big_int: key_big_int.p(),
                _of: PhantomData
            })
        );
        self.find_ordered_hash_table_entry::<_, N, M, K, L>(table, hash, t, result, entry_found, not_found);
    }

    /// Specialization for non-strings, non-numbers. For those we only need
    /// reference equality to compare the keys.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise. If the hash-code has not been computed, it
    /// should be Smi -1.
    pub unsafe fn find_ordered_hash_table_entry_for_other_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        mut key_heap_object: TNode<HeapObject>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        entry_found: Ptr<CodeAssemblerLabel>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) where
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = self.get_hash(key_heap_object);
        result.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(hash)),
        )));
        rt::object!(
            function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = <function_7<*mut TNode<Object>, *mut CodeAssemblerLabel>>::construct::<
                FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>,
            >(FindOrderedHashTableEntryForOtherKeyClosure::<CollectionType> {
                this_: self.p(),
                key_heap_object: key_heap_object.p(),
                _of: PhantomData
            })
        );
        self.find_ordered_hash_table_entry::<_, N, M, K, L>(table, hash, t, result, entry_found, not_found);
    }

    pub unsafe fn transition<TableType: Copy, const N: u8, const M: i32, const K: i32>(
        &self,
        table: TNode<TableType>,
        index: TNode<IntPtrT>,
        update_in_transition: Ptr<function_5<*const __policy_storage, *mut TNode<TableType>, *mut TNode<IntPtrT>>>,
    ) -> pair<TNode<TableType>, TNode<IntPtrT>>
    where
        TNode<HeapObject>: New<TNode<TableType>, TableType>,
    {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(index, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<TableType>,
            var_table = TypedCodeAssemblerVariable::<TableType>::construct_with_initial_value::<N>(
                table,
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(self.load_object_field(
                <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(var_table.value()),
                OrderedHashTable::<TableType, M>::next_table_offset::<K>(),
            )))),
            if_done,
            if_transition,
            BranchHint::None,
        );
        self.bind(if_transition);
        {
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[var_table.cast(), var_index.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto(loop_);
            self.bind(loop_);
            let current_table = var_table.value();
            let current_index = var_index.value();
            let next_table = self.load_object_field(
                <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(current_table),
                OrderedHashTable::<TableType, M>::next_table_offset::<K>(),
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(next_table))),
                done_loop,
                GotoHint::None,
            );
            var_table.assign(cast!(self, next_table, Object, TableType));
            var_index.assign(self.smi_untag(cast!(
                self,
                self.call_builtin_with_2_args::<Object, TableType, Smi>(
                    builtin::OrderedHashTableHealIndex,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    current_table,
                    self.smi_tag(current_index)
                ),
                Object,
                Smi
            )));
            self.goto(loop_);
            self.bind(done_loop);
            // Update with the new {table} and {index}.
            update_in_transition.call_2(var_table.value(), var_index.value());
            self.goto(if_done);
        }
        self.bind(if_done);
        pair::with_u1(var_table.value(), var_index.value())
    }

    pub unsafe fn next_skip_hash_table_holes<TableType: Copy, const N: i32, const M: i32, const K: i32>(
        &self,
        table: TNode<TableType>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TupleJSAnyIntPtrT
    where
        TNode<HeapObject>: New<TNode<TableType>, TableType>,
        OrderedHashTable<TableType, N>: NumberOfElementsOffset + HashTableStartIndex,
        TNode<FixedArray>: New<TNode<TableType>, TableType>,
        TableType: NextSkipHashTableHolesValue,
    {
        // Compute the used capacity for the {table}.
        let number_of_buckets = self.load_and_untag_to_word32_object_field(
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            OrderedHashTable::<TableType, N>::number_of_buckets_offset::<M>(),
        );
        let number_of_elements = self.load_and_untag_to_word32_object_field(
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            <OrderedHashTable<TableType, N> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let number_of_deleted_elements = self.load_and_untag_to_word32_object_field(
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            OrderedHashTable::<TableType, N>::number_of_deleted_elements_offset::<M>(),
        );
        let used_capacity = self.int32_add(number_of_elements, number_of_deleted_elements);
        self.next_skip_hash_table_holes_int32_t::<_, K, N>(table, number_of_buckets, used_capacity, index, if_end)
    }

    pub unsafe fn next_skip_hash_table_holes_int32_t<TableType: Copy, const N: i32, const M: i32>(
        &self,
        table: TNode<TableType>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TupleJSAnyIntPtrT
    where
        TNode<FixedArray>: New<TNode<TableType>, TableType>,
        OrderedHashTable<TableType, M>: HashTableStartIndex,
        TableType: NextSkipHashTableHolesValue,
    {
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_index = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.truncate_int_ptr_to_int32(index), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        self.goto_if_not(
            TNode::from_t_node(self.int32_less_than(
                TNode::from_t_node_int32_t(var_index.value()),
                TNode::from_t_node_int32_t(used_capacity),
            )),
            if_end,
            GotoHint::None,
        );
        let entry_start_position =
            self.int32_add(self.int32_mul(var_index.value(), self.int32_constant(N)), number_of_buckets);
        let entry_key = self.unsafe_load_key_from_ordered_hash_table_entry::<_, M>(
            table,
            self.change_positive_int32_to_int_ptr(entry_start_position),
        );
        var_index.assign(self.int32_add(var_index.value(), self.int32_constant(1)));
        self.branch_integral_t(
            TNode::from_t_node(self.is_hash_table_hole(
                TNode::from_t_node_js_any(entry_key),
                SourceLocation::current(source_location {
                    __ptr: <TableType as NextSkipHashTableHolesValue>::value().p(),
                }),
            )),
            loop_,
            done_loop,
            BranchHint::None,
        );
        self.bind(done_loop);
        let a = self.change_positive_int32_to_int_ptr(entry_start_position);
        let a_2 = self.change_positive_int32_to_int_ptr(var_index.value());
        TupleJSAnyIntPtrT::with_3_values_0(entry_key, a, a_2)
    }

    /// Direct iteration helpers.
    pub unsafe fn next_key_index_pair_unmodified_table<CollectionType: Copy, const N: i32, const M: i32>(
        &self,
        table: TNode<CollectionType>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TorqueStructKeyIndexPair
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, M>: HashTableStartIndex,
        CollectionType: NextSkipHashTableHolesValue,
    {
        // Unmodified tables do not have transitions.
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t =
            self.next_skip_hash_table_holes_int32_t::<_, N, M>(table, number_of_buckets, used_capacity, index, if_end);
        Ptr::to(&mut tie_with_3_args(key.p(), entry_start_position.p(), next_index.p())).assign_js_any(t.p());
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn next_key_index_pair<CollectionType: Copy, const N: i32, const M: i32, const K: i32>(
        &self,
        table: TNode<CollectionType>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TorqueStructKeyIndexPair
    where
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: NumberOfElementsOffset + HashTableStartIndex,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        CollectionType: NextSkipHashTableHolesValue,
    {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = self.next_skip_hash_table_holes::<_, N, M, K>(table, index, if_end);
        Ptr::to(&mut tie_with_3_args(key.p(), entry_start_position.p(), next_index.p())).assign_js_any(t.p());
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn add_to_ordered_hash_table<
        CollectionType: Copy,
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        key: Ptr<TypedCodeAssemblerVariable<JSAny>>,
        grow: Ptr<function_3<TNode<CollectionType>>>,
        store_at_new_entry: Ptr<function_5<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>>,
        store_at_existing_entry: Ptr<
            function_5<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>,
        >,
    ) -> TNode<CollectionType>
    where
        CollectionType: TryLookupOrderedHashTableIndexValue,
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, M>: HashTableStartIndex + NumberOfElementsOffset,
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
    {
        rt::object!(
            TypedCodeAssemblerVariable<CollectionType>,
            table_var = TypedCodeAssemblerVariable::<CollectionType>::construct_with_initial_value::<N>(
                table,
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            entry_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.try_lookup_ordered_hash_table_index::<_, M, K, L, N2>(
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
            TableLookupMode::Add,
        );
        self.bind(entry_found);
        // If we found the entry, we just store the value there.
        store_at_existing_entry.call_2(table, entry_start_position_or_hash.value());
        self.goto(done);
        rt::object!(
            no_hash = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            add_entry =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            store_new_entry =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(not_found);
        // If the key is a Smi, we know the hash has been computed.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(key.value()))),
            add_entry,
            GotoHint::None,
        );
        // If we have a hash code, we can start adding the new entry.
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(entry_start_position_or_hash.value()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            add_entry,
            GotoHint::None,
        );
        // Otherwise, go to runtime to compute the hash code.
        entry_start_position_or_hash.assign(self.smi_untag(self.call_get_or_create_hash_raw(cast!(
            self,
            key.value(),
            JSAny,
            HeapObject
        ))));
        self.goto(add_entry);
        self.bind(add_entry);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            number_of_buckets = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            occupancy = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        // Check we have enough space for the entry.
        number_of_buckets.assign(self.positive_smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                OrderedHashTable::<CollectionType, M>::number_of_buckets_index::<K>(),
                0
            ),
            Object,
            Smi
        )));
        let capacity = self.word_shl_word_t_i32(TNode::from_t_node_int_ptr_t(number_of_buckets.value()), 1);
        let number_of_elements = self.load_and_untag_positive_smi_object_field(
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
            <OrderedHashTable<CollectionType, M> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let number_of_deleted = self.positive_smi_untag(cast!(
            self,
            self.load_object_field(
                <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
                OrderedHashTable::<CollectionType, M>::number_of_deleted_elements_offset::<K>()
            ),
            Object,
            Smi
        ));
        occupancy.assign(self.int_ptr_add(number_of_elements, number_of_deleted));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(TNode::from_t_node_int_ptr_t(occupancy.value()), capacity)),
            store_new_entry,
            GotoHint::None,
        );
        // We do not have enough space, grow the table and reload the relevant
        // fields.
        table_var.assign(grow.call());
        number_of_buckets.assign(self.positive_smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table_var.value()),
                OrderedHashTable::<CollectionType, M>::number_of_buckets_index::<K>(),
                0
            ),
            Object,
            Smi
        )));
        let new_number_of_elements = self.load_and_untag_positive_smi_object_field(
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table_var.value()),
            <OrderedHashTable<CollectionType, M> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let new_number_of_deleted = self.positive_smi_untag(cast!(
            self,
            self.load_object_field(
                <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table_var.value()),
                OrderedHashTable::<CollectionType, M>::number_of_deleted_elements_offset::<K>()
            ),
            Object,
            Smi
        ));
        occupancy.assign(self.int_ptr_add(new_number_of_elements, new_number_of_deleted));
        self.goto(store_new_entry);
        self.bind(store_new_entry);
        self.store_ordered_hash_table_new_entry::<_, M, L, N2>(
            table_var.value(),
            entry_start_position_or_hash.value(),
            number_of_buckets.value(),
            occupancy.value(),
            store_at_new_entry,
        );
        self.goto(done);
        self.bind(done);
        table_var.value()
    }

    /// Generates code to store a new entry into {table}, connecting to the bucket
    /// chain, and updating the bucket head. {store_new_entry} is called to
    /// generate the code to store the payload (e.g., the key and value for
    /// OrderedHashMap).
    pub unsafe fn store_ordered_hash_table_new_entry<CollectionType: Copy, const N: i32, const M: i32, const K: i32>(
        &self,
        table: TNode<CollectionType>,
        hash: TNode<IntPtrT>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
        store_at_new_entry: Ptr<function_5<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>>,
    ) where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex + NumberOfElementsOffset,
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
    {
        let bucket = self.word_and(hash, self.int_ptr_sub(number_of_buckets, self.int_ptr_constant(1)));
        let bucket_entry = cast!(
            self,
            self.unsafe_load_fixed_array_element(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                bucket,
                <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                    .wrapping_mul(TAGGED_SIZE)
            ),
            Object,
            Smi
        );
        // Store the entry elements.
        let entry_start =
            self.int_ptr_add(self.int_ptr_mul(occupancy, self.int_ptr_constant(M as isize)), number_of_buckets);
        store_at_new_entry.call_2(table, entry_start);
        // Connect the element to the bucket chain.
        self.unsafe_store_fixed_array_element_int_ptr_t(
            <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
            entry_start,
            bucket_entry,
            TAGGED_SIZE.wrapping_mul(
                <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index().wrapping_add(K),
            ),
        );
        // Update the bucket head.
        self.unsafe_store_fixed_array_element_int_ptr_t(
            <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
            bucket,
            self.smi_tag(occupancy),
            <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                .wrapping_mul(TAGGED_SIZE),
        );
        // Bump the elements count.
        let number_of_elements = cast!(
            self,
            self.load_object_field(
                <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
                <OrderedHashTable<CollectionType, N> as NumberOfElementsOffset>::number_of_elements_offset()
            ),
            Object,
            Smi
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
            <OrderedHashTable<CollectionType, N> as NumberOfElementsOffset>::number_of_elements_offset(),
            self.smi_add(number_of_elements, self.smi_constant_i32(1)),
        );
    }

    /// Load payload (key or value) from {table} at {entry}.
    pub unsafe fn load_key_from_ordered_hash_table_entry<CollectionType: Copy, const N: i32>(
        &self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<JSAny>
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                entry,
                TAGGED_SIZE.wrapping_mul(
                    <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                ),
                check_bounds
            ),
            Object,
            JSAny
        )
    }

    pub unsafe fn try_lookup_ordered_hash_table_index<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        &self,
        table: TNode<CollectionType>,
        key: Ptr<TypedCodeAssemblerVariable<JSAny>>,
        result: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_entry_found: Ptr<CodeAssemblerLabel>,
        if_not_found: Ptr<CodeAssemblerLabel>,
        mode: TableLookupMode,
    ) where
        CollectionType: TryLookupOrderedHashTableIndexValue,
        __policy_func_112: ConstructTestBodyClosure<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>
            + ConstructTestBodyClosure<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        rt::object!(
            if_key_smi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_key_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_key_heap_number =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_key_bigint =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_key_minus_0 =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(key.value()))),
            if_key_smi,
            GotoHint::None,
        );
        let key_map = self.load_map(cast!(self, key.value(), JSAny, HeapObject));
        self.goto_if(
            TNode::from_t_node(self.is_heap_number_map(
                TNode::from_t_node_map(key_map),
                SourceLocation::current(source_location {
                    __ptr: <CollectionType as TryLookupOrderedHashTableIndexValue>::value().p(),
                }),
            )),
            if_key_heap_number,
            GotoHint::None,
        );
        let key_instance_type = self.load_map_instance_type(key_map);
        self.goto_if(
            TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(key_instance_type))),
            if_key_string,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(key_instance_type))),
            if_key_bigint,
            GotoHint::None,
        );
        self.find_ordered_hash_table_entry_for_other_key::<_, N, M, K, L>(
            table,
            cast!(self, key.value(), JSAny, HeapObject),
            result,
            if_entry_found,
            if_not_found,
        );
        self.bind(if_key_string);
        {
            rt::object!(
                if_unique =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_not_thin =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.is_internalized_string_instance_type(TNode::from_t_node_uint16_t(key_instance_type)),
                ),
                if_unique,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(
                    self.is_set_word32_with_mask(TNode::from_t_node_uint16_t(key_instance_type), THIN_STRING_TAG_BIT),
                ),
                if_not_thin,
                GotoHint::None,
            );
            key.assign(TNode::<JSAny>::from_t_node_string(
                self.load_object_field_as::<String, MachineTypeOf_2<String>>(
                    cast!(self, key.value(), JSAny, HeapObject),
                    offset_of!(ThinString, actual) as i32,
                ),
            ));
            self.goto(if_unique);
            self.bind(if_not_thin);
            {
                let string = cast!(self, key.value(), JSAny, String);
                // If {string} has a hash already, it was looked up before or it is a
                // number. Internalized it becomes a ThinString, and all lookups after
                // this one are fast.
                rt::object!(
                    call_runtime = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(
                        self.is_clear_word32_with_mask(
                            TNode::from_t_node_uint32_t(
                                self.base_torque_generated_exported_macros_assembler
                                    .LoadNameRawHashField(TNode::from_t_node_string(string)),
                            ),
                            Name::HASH_NOT_COMPUTED_MASK as u32,
                        ),
                    ),
                    call_runtime,
                    GotoHint::None,
                );
                if ShortStringCache::ENABLED {
                    rt::object!(
                        TypedCodeAssemblerVariable<String>,
                        var_internalized = TypedCodeAssemblerVariable::<String>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
                        >(self.base_code_assembler.p())
                    );
                    rt::object!(
                        if_cached = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        if_not_cached = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    self.try_lookup_short_string_cache(string, if_cached, var_internalized, if_not_cached);
                    self.bind(if_cached);
                    key.assign(TNode::<JSAny>::from_t_node_string(var_internalized.value()));
                    self.goto(if_unique);
                    self.bind(if_not_cached);
                }
                if matches!(mode, TableLookupMode::Find) {
                    // Keys are internalized, so a string that isn't in the string table is
                    // no key. LookupExisting leaves the hash in a string that it doesn't
                    // find.
                    let function = self.external_constant(ExternalReference::string_table_lookup_existing());
                    let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
                    let existing = cast!(
                        self,
                        self.call_c_function_with_2_cargs::<ExternalReference, String>(
                            function.to_node_ptr(),
                            optional_3::from_value(MachineType::AnyTagged()),
                            make_pair::<
                                MachineType,
                                Ptr<TNode<ExternalReference>>,
                                _,
                                _,
                                MachineType,
                                TNode<ExternalReference>,
                            >(MachineType::Pointer(), isolate_ptr),
                            make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                                MachineType::AnyTagged(),
                                string
                            )
                        ),
                        Object
                    );
                    self.goto_if(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(existing))),
                        if_not_found,
                        GotoHint::None,
                    );
                    key.assign(cast!(self, existing, Object, JSAny));
                    self.goto(if_unique);
                } else {
                    self.goto(call_runtime);
                }
                self.bind(call_runtime);
                key.assign(cast!(
                    self,
                    CodeAssembler::call_runtime_with_arg_2::<Object, String>(
                        self,
                        FunctionId::InternalizeString,
                        TNode::from_t_node_smi(self.no_context_constant()),
                        string
                    ),
                    Object,
                    JSAny
                ));
                self.goto(if_unique);
            }
            self.bind(if_unique);
            self.find_ordered_hash_table_entry_for_string_key::<_, N, M, K, L>(
                table,
                cast!(self, key.value(), JSAny, String),
                result,
                if_entry_found,
                if_not_found,
            );
        }
        self.bind(if_key_heap_number);
        let number = self.load_heap_number_value(cast!(self, key.value(), JSAny, HeapObject));
        self.goto_if(
            TNode::from_t_node(self.float64_equal(number, self.float64_constant(0.0))),
            if_key_minus_0,
            GotoHint::None,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        self.find_ordered_hash_table_entry_for_heap_number_key::<_, N, M, K, L>(
            table,
            cast!(self, key.value(), JSAny, HeapNumber),
            result,
            if_entry_found,
            if_not_found,
        );
        self.bind(if_key_minus_0);
        key.assign(TNode::<JSAny>::from_t_node_smi(self.smi_constant_i32(0)));
        self.goto(if_key_smi);
        self.bind(if_key_smi);
        self.find_ordered_hash_table_entry_for_smi_key::<_, N, M, K, L>(
            table,
            cast!(self, key.value(), JSAny, Smi),
            result,
            if_entry_found,
            if_not_found,
        );
        self.bind(if_key_bigint);
        self.find_ordered_hash_table_entry_for_bigint_key::<_, N, M, K, L>(
            table,
            cast!(self, key.value(), JSAny, BigInt),
            result,
            if_entry_found,
            if_not_found,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerVtable {
    pub destroy: unsafe fn(*mut CollectionsBuiltinsAssembler),
    pub delete: unsafe fn(*mut CollectionsBuiltinsAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut CollectionsBuiltinsAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut CollectionsBuiltinsAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut CollectionsBuiltinsAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for CollectionsBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectionsBuiltinsAssembler) { CollectionsBuiltinsAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<CollectionsBuiltinsAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectionsBuiltinsAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                (*p0).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                (*p0).allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler {
    pub base: BaseCollectionsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakCollectionsBuiltinsAssembler, base: BaseCollectionsAssembler);

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { BaseCollectionsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        BaseCollectionsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn get_entries_if_fast_collection_or_iterable(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: Ptr<TypedCodeAssemblerVariable<HeapObject>>,
        var_number_of_elements: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_not_fast_collection: Ptr<CodeAssemblerLabel>,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn add_constructor_entries_from_fast_collection(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        unreachable!()
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakCollectionsBuiltinsAssembler),
    pub delete: unsafe fn(*mut WeakCollectionsBuiltinsAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakCollectionsBuiltinsAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut WeakCollectionsBuiltinsAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakCollectionsBuiltinsAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakCollectionsBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionsBuiltinsAssembler) { WeakCollectionsBuiltinsAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE: rt::Const<
    (rt::VTable<WeakCollectionsBuiltinsAssemblerVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakCollectionsBuiltinsAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            (*p0).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            (*p0).allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Adds an entry to a collection.  For Maps, properly handles extracting the
    /// key and value from the entry (see LoadKeyValue()).
    pub unsafe fn add_constructor_entry(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        collection: TNode<JSAny>,
        add_function: TNode<Object>,
        key_value: TNode<JSAny>,
        if_may_have_side_effects: Ptr<CodeAssemblerLabel>,
        if_exception: Ptr<CodeAssemblerLabel>,
        var_exception: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) {
        rt::object!(
            handler = ScopedExceptionHandler::construct_code_assembler_label(
                self.base_code_assembler.p(),
                if_exception,
                var_exception
            )
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
            let pair: TorqueStructKeyValuePair = if !if_may_have_side_effects.is_null() {
                self.base_torque_generated_exported_macros_assembler.LoadKeyValuePairNoSideEffects(
                    context,
                    key_value,
                    if_may_have_side_effects,
                )
            } else {
                self.base_torque_generated_exported_macros_assembler.LoadKeyValuePair(context, key_value)
            };
            let key_n = TNode::<Object>::from_t_node_js_any(pair.key);
            let value_n = TNode::<Object>::from_t_node_js_any(pair.value);
            self.call_js_any_with_2_args::<Object, Object>(context, add_function, collection, key_n, value_n);
        } else {
            rt::dcheck!(matches!(
                variant,
                BaseCollectionsAssemblerVariant::Set | BaseCollectionsAssemblerVariant::WeakSet
            ));
            self.call_js_any_with_arg::<Object, JSAny>(context, add_function, collection, key_value);
        }
    }

    /// Adds constructor entries to a collection.  Choosing a fast path when
    /// possible.
    pub unsafe fn add_constructor_entries(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        collection: TNode<JSAnyNotSmi>,
        initial_entries: TNode<JSAny>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_at_least_space_for = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_entries_table = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                TNode::<HeapObject>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_mode = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                self.int32_constant(AddConstructorEntriesMode::Slow as i32), self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_fast_js_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            allocate_table =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // The slow path is taken if the initial add function is modified. This check
        // must precede the Set fast path below, which has the side effect of
        // exhausting {initial_entries} if it is a JSSetIterator.
        self.goto_if_initial_add_function_modified(
            variant,
            native_context,
            TNode::from_t_node_js_any_not_smi(collection),
            allocate_table,
        );
        self.goto_if(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsFastJSArrayWithNoCustomIteration(context, TNode::from_t_node_js_any(initial_entries)),
            ),
            if_fast_js_array,
            GotoHint::None,
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            self.get_entries_if_fast_collection_or_iterable(
                variant,
                TNode::from_t_node_js_any(initial_entries),
                context,
                var_entries_table,
                var_at_least_space_for,
                allocate_table,
            );
            var_mode.assign(self.int32_constant(AddConstructorEntriesMode::FastCollection as i32));
            self.goto(allocate_table);
        } else {
            self.goto(allocate_table);
        }
        self.bind(if_fast_js_array);
        var_mode.assign(self.int32_constant(AddConstructorEntriesMode::FastJSArray as i32));
        if matches!(variant, BaseCollectionsAssemblerVariant::WeakSet | BaseCollectionsAssemblerVariant::WeakMap) {
            var_at_least_space_for.assign(self.positive_smi_untag(self.load_fast_js_array_length(cast!(
                self,
                initial_entries,
                JSAny,
                JSArray
            ))));
        } else {
            // TODO(ishell): consider using array length for all collections
            const { assert!(INITIAL_CAPACITY == INITIAL_CAPACITY) };
            var_at_least_space_for.assign(self.int_ptr_constant(INITIAL_CAPACITY as isize));
        }
        self.goto(allocate_table);
        rt::object!(
            TypedCodeAssemblerVariable<JSReceiver>,
            var_iterator_object = TypedCodeAssemblerVariable::<JSReceiver>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            from_fast_jsarray =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            from_fast_collection =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow_loop = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.bind(allocate_table);
        let table = self.allocate_table(variant, var_at_least_space_for.value());
        self.store_object_field_object(
            TNode::from_t_node_js_any_not_smi(collection),
            self.get_table_offset(variant),
            TNode::from_t_node_heap_object(table),
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(var_mode.value()),
                    TNode::from_t_node_int32_t(self.int32_constant(AddConstructorEntriesMode::FastCollection as i32)),
                )),
                from_fast_collection,
                GotoHint::None,
            );
        }
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(var_mode.value()),
                TNode::from_t_node_int32_t(self.int32_constant(AddConstructorEntriesMode::FastJSArray as i32)),
            )),
            from_fast_jsarray,
            slow_loop,
            BranchHint::None,
        );
        self.bind(from_fast_jsarray);
        {
            rt::object!(
                if_exception_during_fast_iteration =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.int_ptr_constant(0), self.base_code_assembler.p())
            );
            let initial_entries_jsarray = self.unchecked_cast_t_node::<JSArray, JSAny>(initial_entries);
            rt::object!(
                if_may_have_side_effects =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception_during_fast_iteration,
                        var_exception
                    )
                );
                self.add_constructor_entries_from_fast_js_array(
                    variant,
                    context,
                    TNode::from_t_node_native_context(native_context),
                    TNode::from_t_node_js_any_not_smi(collection),
                    initial_entries_jsarray,
                    if_may_have_side_effects,
                    var_index,
                );
            }
            self.goto(exit);
            if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
                self.bind(if_may_have_side_effects);
                var_mode.assign(self.int32_constant(AddConstructorEntriesMode::Slow as i32));
                self.goto(allocate_table);
            }
            self.bind(if_exception_during_fast_iteration);
            // In case exception is thrown during collection population, materialize
            // the iteator and execute iterator closing protocol. It might be
            // non-trivial in case "return" callback is added somewhere in the
            // iterator's prototype chain.
            let next_index = self.int_ptr_add(var_index.value(), self.int_ptr_constant(1));
            var_iterator_object.assign(TNode::<JSReceiver>::from_t_node_js_array_iterator(
                self.base_torque_generated_exported_macros_assembler.CreateArrayIterator(
                    self.load_native_context(context),
                    TNode::from_t_node_js_array(self.unchecked_cast_t_node::<JSArray, JSAny>(initial_entries)),
                    IterationKind::Values,
                    TNode::from_t_node_smi(self.smi_tag(next_index)),
                ),
            ));
            self.goto(if_exception);
        }
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            self.bind(from_fast_collection);
            self.add_constructor_entries_from_fast_collection(
                variant,
                TNode::from_t_node_js_any_not_smi(collection),
                var_entries_table.value(),
            );
            self.goto(exit);
        }
        self.bind(slow_loop);
        self.add_constructor_entries_from_iterable(
            variant,
            context,
            TNode::from_t_node_native_context(native_context),
            TNode::from_t_node_js_any_not_smi(collection),
            initial_entries,
            if_exception,
            var_iterator_object,
            var_exception,
        );
        self.goto(exit);
        self.bind(if_exception);
        let message = TNode::<HeapObject>::from_t_node_the_hole_union(self.get_pending_message());
        self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        // iterator.next field is not used by IteratorCloseOnException.
        let iterator = TorqueStructIteratorRecord { object: var_iterator_object.value(), next: TNode::new() };
        self.base_torque_generated_exported_macros_assembler.IteratorCloseOnException(context, iterator.object);
        self.call_runtime_t_node_object::<HeapObject>(
            FunctionId::ReThrowWithMessage,
            TNode::from_t_node_context(context),
            var_exception.value(),
            message,
        );
        self.unreachable();
        self.bind(exit);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddConstructorEntriesMode {
    Slow,
    FastJSArray,
    FastCollection,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Fast path for adding constructor entries.  Assumes the entries are a fast
    /// JS array (see CodeStubAssembler::BranchIfFastJSArray()).
    pub unsafe fn add_constructor_entries_from_fast_js_array(
        &self,
        mut variant: BaseCollectionsAssemblerVariant,
        mut context: TNode<Context>,
        native_context: TNode<Context>,
        mut collection: TNode<JSAny>,
        fast_jsarray: TNode<JSArray>,
        mut if_may_have_side_effects: Ptr<CodeAssemblerLabel>,
        var_current_index: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
    ) {
        let mut elements = self.load_elements(TNode::from_t_node_js_array(fast_jsarray));
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_array(fast_jsarray));
        let mut add_func = self.get_initial_add_function(variant, native_context);
        let length = self.positive_smi_untag(self.load_fast_js_array_length(fast_jsarray));
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_doubles =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_smiorobjects =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            exit,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_fast_smi_or_tagged_elements_kind(elements_kind)),
            if_smiorobjects,
            if_doubles,
            BranchHint::None,
        );
        self.bind(if_smiorobjects);
        let set_entry = BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
            this_: self.p(),
            elements: elements.p(),
            variant: variant.p(),
            context: context.p(),
            collection: collection.p(),
            add_func: add_func.p(),
            if_may_have_side_effects: if_may_have_side_effects.p(),
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection.
        {
            let a = self.int_ptr_constant(0);
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
                >(set_entry)
            );
            self.build_fast_loop_typed_code_assembler_variable(
                var_current_index,
                a,
                length,
                t,
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        self.goto(exit);
        self.bind(if_doubles);
        // A Map constructor requires entries to be arrays (ex. [key, value]),
        // so a FixedDoubleArray can never succeed.
        if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
            let element = self.load_and_normalize_fixed_double_array_element(
                TNode::from_t_node_fixed_array_base(elements),
                self.int_ptr_constant(0),
            );
            self.throw_type_error_object(
                context,
                MessageTemplate::IteratorValueNotAnObject,
                optional_3::from_value_2(element),
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
            );
        } else {
            rt::dcheck!(matches!(
                variant,
                BaseCollectionsAssemblerVariant::Set | BaseCollectionsAssemblerVariant::WeakSet
            ));
            let set_entry = BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
                this_: self.p(),
                elements: elements.p(),
                variant: variant.p(),
                context: context.p(),
                collection: collection.p(),
                add_func: add_func.p(),
            };
            {
                let a = self.int_ptr_constant(0);
                rt::object!(
                    function<*const __policy_storage, *mut TNode<IntPtrT>>,
                    t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2,
                    >(set_entry)
                );
                self.build_fast_loop_typed_code_assembler_variable(
                    var_current_index,
                    a,
                    length,
                    t,
                    1,
                    CodeStubAssembler::NO_LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            self.goto(exit);
        }
        self.bind(exit);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
    pub this_: Ptr<BaseCollectionsAssembler>,
    pub elements: Ptr<TNode<FixedArrayBase>>,
    pub variant: Ptr<BaseCollectionsAssemblerVariant>,
    pub context: Ptr<TNode<Context>>,
    pub collection: Ptr<TNode<JSAny>>,
    pub add_func: Ptr<TNode<JSFunction>>,
    pub if_may_have_side_effects: Ptr<Ptr<CodeAssemblerLabel>>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        let element = cast_2!(
            self,
            self.this_.load_and_normalize_fixed_array_element(
                cast_2!(self, *self.elements, FixedArrayBase, FixedArray),
                index
            ),
            Object,
            JSAny
        );
        self.this_.add_constructor_entry(
            *self.variant,
            *self.context,
            *self.collection,
            TNode::from_t_node_js_function(*self.add_func),
            element,
            *self.if_may_have_side_effects,
            Ptr::null(),
            Ptr::null(),
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
    pub this_: Ptr<BaseCollectionsAssembler>,
    pub elements: Ptr<TNode<FixedArrayBase>>,
    pub variant: Ptr<BaseCollectionsAssemblerVariant>,
    pub context: Ptr<TNode<Context>>,
    pub collection: Ptr<TNode<JSAny>>,
    pub add_func: Ptr<TNode<JSFunction>>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        let entry = cast_2!(
            self,
            self.this_.load_and_normalize_fixed_double_array_element(
                TNode::from_t_node_fixed_array_base(*self.elements),
                self.this_.unchecked_cast_t_node::<IntPtrT, IntPtrT>(index)
            ),
            Object,
            JSAny
        );
        self.this_.add_constructor_entry(
            *self.variant,
            *self.context,
            *self.collection,
            TNode::from_t_node_js_function(*self.add_func),
            entry,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        );
    }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Adds constructor entries to a collection using the iterator protocol.
    pub unsafe fn add_constructor_entries_from_iterable(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        native_context: TNode<Context>,
        collection: TNode<JSAny>,
        iterable: TNode<JSAny>,
        if_exception: Ptr<CodeAssemblerLabel>,
        var_iterator_object: Ptr<TypedCodeAssemblerVariable<JSReceiver>>,
        var_exception: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) {
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let add_func = self.get_add_function(variant, context, collection);
        rt::object!(iterator_assembler = IteratorBuiltinsAssembler::construct(self.state()));
        let iterator = iterator_assembler.get_iterator(context, iterable);
        var_iterator_object.assign(iterator.object);
        let fast_iterator_result_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(native_context, ContextField::ITERATOR_RESULT_MAP_INDEX as i32),
            Object,
            Map
        );
        self.goto(loop_);
        self.bind(loop_);
        let next = iterator_assembler.iterator_step_code_assembler_label(
            context,
            iterator.p(),
            exit,
            optional_3::from_value_2(fast_iterator_result_map),
        );
        let next_value =
            iterator_assembler.iterator_value(context, next, optional_3::from_value_2(fast_iterator_result_map));
        self.add_constructor_entry(
            variant,
            context,
            collection,
            add_func,
            next_value,
            Ptr::null(),
            if_exception,
            var_exception,
        );
        self.goto(loop_);
        self.bind(exit);
    }

    /// Gets root index for the name of the add/set function.
    pub unsafe fn get_add_function_name_index(&self, variant: BaseCollectionsAssemblerVariant) -> RootIndex {
        match variant {
            BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap => RootIndex::KsetString,
            BaseCollectionsAssemblerVariant::Set | BaseCollectionsAssemblerVariant::WeakSet => RootIndex::KaddString,
        }
    }

    /// Checks whether {collection}'s initial add/set function has been modified
    /// (depending on {variant}, loaded from {native_context}).
    pub unsafe fn goto_if_initial_add_function_modified(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<NativeContext>,
        collection: TNode<HeapObject>,
        if_modified: Ptr<CodeAssemblerLabel>,
    ) {
        // TODO(jgruber): Investigate if this should also fall back to full prototype
        // verification.
        let mut property_to_check = DescriptorIndexNameValue {
            descriptor_index: JSCollection::ADD_FUNCTION_DESCRIPTOR_INDEX,
            name_root_index: self.get_add_function_name_index(variant),
            expected_value_context_index: NO_CONTEXT_INDEX,
        };
        rt::object!(
            prototype_check_assembler = PrototypeCheckAssembler::construct(
                self.state(),
                GOTO_IF_INITIAL_ADD_FUNCTION_MODIFIED_FLAGS,
                native_context,
                self.get_initial_collection_prototype(variant, TNode::from_t_node_native_context(native_context)),
                Vector::with_data(property_to_check.p(), 1)
            )
        );
        let prototype =
            TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(self.load_map(collection)));
        rt::object!(
            if_unmodified =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        prototype_check_assembler.check_and_branch(prototype, if_unmodified, if_modified);
        self.bind(if_unmodified);
    }
}

/// TODO(jgruber): Investigate if this should also fall back to full prototype
/// verification.
#[cfg(feature = "builtins")]
pub const GOTO_IF_INITIAL_ADD_FUNCTION_MODIFIED_FLAGS: Flags<u32, u32, u32> =
    Flags::<u32, u32, u32> { mask: 1, _of: PhantomData };

pub const NO_CONTEXT_INDEX: i32 = -1;

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Constructs a collection instance. Choosing a fast path when possible.
    pub unsafe fn allocate_js_collection(
        &self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        let is_target_unmodified = self.tagged_equal(
            TNode::from_t_node_js_function(constructor),
            TNode::from_t_node_js_receiver(new_target),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_732_VALUE.p() }),
        );
        self.select::<JSObject, { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 }>(
            is_target_unmodified,
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<JSObject>>>(rt::function!(
                    move || self.allocate_js_collection_fast(constructor)
                ))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<JSObject>>>(rt::function!(
                    move || self.allocate_js_collection_slow(context, constructor, new_target)
                ))
                .0,
            ),
            BranchHint::None,
        )
    }

    /// Fast path for constructing a collection instance if the constructor
    /// function has not been modified.
    pub unsafe fn allocate_js_collection_fast(&self, constructor: TNode<JSFunction>) -> TNode<JSObject> {
        let initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(constructor), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        self.allocate_js_object_from_map(
            initial_map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        )
    }

    /// Fallback for constructing a collection instance if the constructor function
    /// has been modified.
    pub unsafe fn allocate_js_collection_slow(
        &self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
        constructor_assembler.fast_new_object(context, constructor, new_target)
    }

    /// Main entry point for a collection constructor builtin.
    pub unsafe fn generate_constructor(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        constructor_function_name: Handle_2<String>,
        new_target: TNode<Object>,
        argc: TNode<IntPtrT>,
        context: TNode<Context>,
    ) {
        let iterable_arg: i32 = 0;
        rt::local!(args = CodeStubArguments::construct(self.base.p(), argc));
        let iterable = args.get_optional_argument_value_i32(iterable_arg);
        rt::object!(
            if_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1539_VALUE.p() }),
            )),
            if_undefined,
            GotoHint::None,
        );
        let native_context = self.load_native_context(context);
        let collection = self.allocate_js_collection(
            context,
            self.get_constructor(variant, TNode::from_t_node_native_context(native_context)),
            cast!(self, new_target, Object, JSReceiver),
        );
        rt::object!(
            add_constructor_entries =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // The empty case.
        //
        // This is handled specially to simplify add_constructor_entries, which is
        // complex and contains multiple fast paths.
        self.goto_if_not(
            TNode::from_t_node(self.is_null_or_undefined(TNode::from_t_node_js_any(iterable))),
            add_constructor_entries,
            GotoHint::None,
        );
        let table = self.allocate_table(variant, self.int_ptr_constant(0));
        self.store_object_field_object(
            TNode::from_t_node_js_object(collection),
            self.get_table_offset(variant),
            TNode::from_t_node_heap_object(table),
        );
        args.pop_and_return(TNode::from_t_node_js_object(collection));
        self.bind(add_constructor_entries);
        self.add_constructor_entries(
            variant,
            context,
            native_context,
            TNode::from_t_node_js_object(collection),
            iterable,
        );
        args.pop_and_return(TNode::from_t_node_js_object(collection));
        self.bind(if_undefined);
        self.throw_type_error_object(
            context,
            MessageTemplate::ConstructorNotFunction,
            optional_3::from_value_3::<_, String>(
                self.heap_constant_no_hole::<String, Handle_2<String>>(constructor_function_name),
            ),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    /// Retrieves the collection function that adds an entry. `set` for Maps and
    /// `add` for Sets.
    pub unsafe fn get_add_function(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        collection: TNode<JSAny>,
    ) -> TNode<Object> {
        let add_func_name = Handle_2::<String>::from_handle::<InternalizedString>(
            if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
                self.isolate().factory().set_string_2()
            } else {
                self.isolate().factory().add_string()
            },
        );
        let add_func = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            collection,
            Handle_2::from_handle(add_func_name),
        ));
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notcallable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(add_func))),
            if_notcallable,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_callable(cast!(self, add_func, Object, HeapObject))),
            if_notcallable,
            GotoHint::None,
        );
        self.goto(exit);
        self.bind(if_notcallable);
        self.throw_type_error_object(
            context,
            MessageTemplate::PropertyNotFunction,
            optional_3::from_value_2(add_func),
            optional_3::from_value_3::<_, String>(
                self.heap_constant_no_hole::<String, Handle_2<String>>(add_func_name),
            ),
            optional_3::from_value_3::<_, JSAny>(collection),
        );
        self.bind(exit);
        add_func
    }

    /// Retrieves the collection constructor function.
    pub unsafe fn get_constructor(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::JS_MAP_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::JS_SET_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::JS_WEAK_MAP_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::JS_WEAK_SET_FUN_INDEX as i32,
        };
        cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(native_context, index),
            Object,
            JSFunction
        )
    }

    /// Retrieves the initial collection function that adds an entry. Should only
    /// be called when it is certain that a collection prototype's map hasn't been
    /// changed.
    pub unsafe fn get_initial_add_function(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::MAP_SET_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::SET_ADD_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::WEAKMAP_SET_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::WEAKSET_ADD_INDEX as i32,
        };
        cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(native_context, index),
            Object,
            JSFunction
        )
    }

    /// Retrieves the offset to access the backing table from the collection.
    pub unsafe fn get_table_offset(&self, variant: BaseCollectionsAssemblerVariant) -> i32 {
        match variant {
            BaseCollectionsAssemblerVariant::Map => offset_of!(JSMap, base.table) as i32,
            BaseCollectionsAssemblerVariant::Set => offset_of!(JSSet, base.table) as i32,
            BaseCollectionsAssemblerVariant::WeakMap => offset_of!(JSWeakMap, base.table) as i32,
            BaseCollectionsAssemblerVariant::WeakSet => offset_of!(JSWeakSet, base.table) as i32,
        }
    }

    /// https://tc39.es/ecma262/#sec-canbeheldweakly
    pub unsafe fn goto_if_cannot_be_held_weakly(
        &self,
        obj: TNode<Object>,
        if_cannot_be_held_weakly: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            check_symbol_key =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_not_in_shared_space =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(obj))),
            if_cannot_be_held_weakly,
            GotoHint::None,
        );
        let instance_type = self.load_map_instance_type(self.load_map(cast!(self, obj, Object, HeapObject)));
        self.goto_if_not(
            TNode::from_t_node(self.is_js_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            check_symbol_key,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_wasm_object_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            check_not_in_shared_space,
            GotoHint::None,
        );
        self.goto(end);
        self.bind(check_not_in_shared_space);
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_page_flag_set(
                    self.bitcast_tagged_to_word(obj),
                    MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as i32,
                ),
            ),
            if_cannot_be_held_weakly,
            end,
            BranchHint::None,
        );
        self.bind(check_symbol_key);
        self.goto_if_not(
            TNode::from_t_node(self.is_symbol_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            if_cannot_be_held_weakly,
            GotoHint::None,
        );
        let flags =
            self.base_torque_generated_exported_macros_assembler.LoadSymbolFlags(cast!(self, obj, Object, Symbol));
        self.branch_integral_t(
            TNode::<IntegralT>::from_t_node_word32_t(
                self.word32_and_word32_t(TNode::from_t_node_uint32_t(flags), <BitField<bool, 3, 1>>::MASK_BOOL as i32),
            ),
            if_cannot_be_held_weakly,
            end,
            BranchHint::None,
        );
        self.bind(end);
    }

    /// Gets the initial prototype map for given collection {variant}.
    pub unsafe fn get_initial_collection_prototype(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<Map> {
        let initial_prototype_index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
        };
        cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(native_context, initial_prototype_index),
            Object,
            Map
        )
    }

    /// Determines whether the collection's prototype has been modified.
    pub unsafe fn has_initial_collection_prototype(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
        collection: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let collection_proto_map = self.load_map(TNode::from_t_node_js_prototype(
            self.load_map_prototype(self.load_map(cast!(self, collection, JSAny, HeapObject))),
        ));
        self.tagged_equal(
            TNode::from_t_node_map(collection_proto_map),
            TNode::from_t_node_map(self.get_initial_collection_prototype(variant, native_context)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() }),
        )
    }

    /// Loads an element from a fixed array.  If the element is the hole, returns
    /// `undefined`.
    pub unsafe fn load_and_normalize_fixed_array_element(
        &self,
        elements: TNode<FixedArray>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        let element = self.unsafe_load_fixed_array_element(elements, index, 0);
        let a = self.is_the_hole(
            element,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1639_VALUE.p() }),
        );
        rt::object!(
            function_3<TNode<Object>>,
            t = function_3::<TNode<Object>>::construct::<LoadAndNormalizeFixedArrayElementClosure>(
                LoadAndNormalizeFixedArrayElementClosure { this_: self.p() }
            )
        );
        rt::scoped!(function_3<TNode<Object>>, t_2 = rt::function!(move || element));
        self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(a, t, t_2.p(), BranchHint::None)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadAndNormalizeFixedArrayElementClosure {
    pub this_: Ptr<BaseCollectionsAssembler>,
}

#[cfg(feature = "builtins")]
impl LoadAndNormalizeFixedArrayElementClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<Undefined>> { self.this_.undefined_constant() }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Loads an element from a fixed double array.  If the element is the hole,
    /// returns `undefined`.
    pub unsafe fn load_and_normalize_fixed_double_array_element(
        &self,
        elements: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            entry = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_hole_or_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let element = self.load_fixed_double_array_element(
            cast!(self, elements, HeapObject, FixedDoubleArray),
            index,
            if_hole_or_undefined,
            if_hole_or_undefined,
            MachineType::Float64(),
        );
        // not hole
        entry.assign(TNode::<Object>::from_t_node_heap_number(self.allocate_heap_number_with_value(element)));
        self.goto(next);
        self.bind(if_hole_or_undefined);
        entry.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
        self.goto(next);
        self.bind(next);
        entry.value()
    }
}

pub trait HashTableStartIndex: Sized {
    unsafe fn hash_table_start_index() -> i32;
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// a helper function to unwrap a fast js collection and load its length.
    /// var_entries_table is a variable meant to store the unwrapped collection.
    /// var_number_of_elements is a variable meant to store the length of the
    /// unwrapped collection. the function jumps to if_not_fast_collection if the
    /// collection is not a fast js collection.
    pub unsafe fn get_entries_if_fast_collection_or_iterable(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: Ptr<TypedCodeAssemblerVariable<HeapObject>>,
        var_number_of_elements: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_not_fast_collection: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_fast_js_set =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::dcheck!(matches!(variant, BaseCollectionsAssemblerVariant::Set));
        self.branch_if_iterable_with_original_value_set_iterator(
            initial_entries,
            context,
            if_fast_js_set,
            if_not_fast_collection,
        );
        self.bind(if_fast_js_set);
        var_entries_table.assign(TNode::<HeapObject>::from_t_node_ordered_hash_set(
            self.set_or_set_iterator_to_set(initial_entries),
        ));
        let size_smi = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            var_entries_table.value(),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        var_number_of_elements.assign(self.positive_smi_untag(size_smi));
        self.goto(exit);
        self.bind(exit);
    }

    /// Adds constructor entries to a collection when constructing from a Set
    pub unsafe fn add_constructor_entries_from_set(&self, collection: TNode<JSSet>, mut table: TNode<OrderedHashSet>) {
        let mut entry_table = self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
            TNode::<HeapObject>::from_t_node_js_set(collection),
            self.get_table_offset(BaseCollectionsAssemblerVariant::Set),
        );
        let number_of_buckets = self.positive_smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                TNode::from_t_node_ordered_hash_set(table),
                OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                0
            ),
            Object,
            Smi
        ));
        let number_of_elements = self.load_and_untag_positive_smi_object_field(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
        );
        let number_of_deleted_elements = self.positive_smi_untag(cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_ordered_hash_set(table),
                OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<
                    { OrderedHashSet::PREFIX_SIZE },
                >()
            ),
            Object,
            Smi
        ));
        let used_capacity = self.int_ptr_add(number_of_elements, number_of_deleted_elements);
        let loop_bound = self.int_ptr_add(
            self.int_ptr_mul(
                used_capacity,
                self.int_ptr_constant(OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE as isize),
            ),
            number_of_buckets,
        );
        let mut number_of_buckets_entry_table = self.positive_smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                TNode::from_t_node_ordered_hash_set(entry_table),
                OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                0
            ),
            Object,
            Smi
        ));
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            entry_key = TypedCodeAssemblerVariable::<JSAny>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry_table_occupancy = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        let loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_entry_table_occupancy.cast()]),
            self.zone(),
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let set_entry = AddConstructorEntriesFromSetClosure {
            entry_key,
            this_: self.p(),
            table: table.p(),
            entry_table: entry_table.p(),
            number_of_buckets_entry_table: number_of_buckets_entry_table.p(),
            var_entry_table_occupancy,
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection. The iteration is based on the layout of the ordered hash
        // table.
        {
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    AddConstructorEntriesFromSetClosure,
                >(set_entry)
            );
            self.build_fast_loop_code_assembler_variable_list::<IntPtrT, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(loop_vars.p(), number_of_buckets, loop_bound, t, OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE, CodeStubAssembler::NO_LOOP_UNROLLING, IndexAdvanceMode::Post);
        }
        self.goto(exit);
        self.bind(exit);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddConstructorEntriesFromSetClosure {
    pub entry_key: Ptr<TypedCodeAssemblerVariable<JSAny>>,
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub table: Ptr<TNode<OrderedHashSet>>,
    pub entry_table: Ptr<TNode<OrderedHashSet>>,
    pub number_of_buckets_entry_table: Ptr<TNode<IntPtrT>>,
    pub var_entry_table_occupancy: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
}

#[cfg(feature = "builtins")]
impl AddConstructorEntriesFromSetClosure {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        self.entry_key.assign(self.this_.unsafe_load_key_from_ordered_hash_table_entry::<_, 1>(*self.table, index));
        rt::object!(
            if_key_is_not_hole =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            continue_loop =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.is_hash_table_hole(
                TNode::from_t_node_js_any(self.entry_key.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_219_VALUE.p() }),
            )),
            continue_loop,
            if_key_is_not_hole,
            BranchHint::None,
        );
        self.this_.bind(if_key_is_not_hole);
        self.this_.add_new_to_ordered_hash_set(
            *self.entry_table,
            self.entry_key.value(),
            *self.number_of_buckets_entry_table,
            self.var_entry_table_occupancy.value(),
        );
        self.this_.increment::<IntPtrT>(self.var_entry_table_occupancy, 1);
        self.this_.goto(continue_loop);
        self.this_.bind(continue_loop);
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// a helper to load constructor entries from a fast js collection.
    pub unsafe fn add_constructor_entries_from_fast_collection(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            self.add_constructor_entries_from_set(
                cast!(self, collection, HeapObject, JSSet),
                cast!(self, source_table, HeapObject, OrderedHashSet),
            );
        }
    }

    pub unsafe fn allocate_table(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        if matches!(variant, BaseCollectionsAssemblerVariant::Map) {
            TNode::<HeapObject>::from_t_node_ordered_hash_map(self.allocate_ordered_hash_map())
        } else {
            rt::dcheck!(matches!(variant, BaseCollectionsAssemblerVariant::Set));
            let capacity = self.hash_table_compute_capacity(at_least_space_for);
            TNode::<HeapObject>::from_t_node_ordered_hash_set(self.allocate_ordered_hash_set_with_capacity(capacity))
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapConstructor".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            768,
        );
        assembler.emit_builtin_prolog(builtin::MapConstructor);
        assembler.generate_map_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapConstructorAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapConstructorAssembler {
    pub unsafe fn generate_map_constructor_impl(&self) {
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() }),
        );
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::JSActualArgumentsCount,
            )));
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1285_VALUE.p() }),
        );
        self.generate_constructor(
            BaseCollectionsAssemblerVariant::Map,
            Handle_2::from_handle(self.isolate().factory().map_string()),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_CONSTRUCTOR_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapConstructorAssemblerVtable {
    pub destroy: unsafe fn(*mut MapConstructorAssembler),
    pub delete: unsafe fn(*mut MapConstructorAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapConstructorAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapConstructorAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapConstructorAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapConstructorAssembler) { MapConstructorAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapConstructorAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetConstructor".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            778,
        );
        assembler.emit_builtin_prolog(builtin::SetConstructor);
        assembler.generate_set_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetConstructorAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetConstructorAssembler {
    pub unsafe fn generate_set_constructor_impl(&self) {
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1755_VALUE.p() }),
        );
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::JSActualArgumentsCount,
            )));
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1313_VALUE.p() }),
        );
        self.generate_constructor(
            BaseCollectionsAssemblerVariant::Set,
            Handle_2::from_handle(self.isolate().factory().set_string()),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_CONSTRUCTOR_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetConstructorAssemblerVtable {
    pub destroy: unsafe fn(*mut SetConstructorAssembler),
    pub delete: unsafe fn(*mut SetConstructorAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetConstructorAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetConstructorAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetConstructorAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetConstructorAssembler) { SetConstructorAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetConstructorAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn call_get_or_create_hash_raw(&self, key: TNode<HeapObject>) -> TNode<Smi> {
        let function_addr = self.external_constant(ExternalReference::get_or_create_hash_raw());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result =
            cast!(
                self,
                self.call_c_function_with_2_cargs::<ExternalReference, HeapObject>(
                    function_addr.to_node_ptr(),
                    optional_3::from_value_2(type_tagged),
                    make_pair::<
                        Ptr<MachineType>,
                        Ptr<TNode<ExternalReference>>,
                        _,
                        _,
                        MachineType,
                        TNode<ExternalReference>,
                    >(type_ptr, isolate_ptr),
                    make_pair::<Ptr<MachineType>, Ptr<TNode<HeapObject>>, _, _, MachineType, TNode<HeapObject>>(
                        type_tagged,
                        key
                    )
                ),
                Smi
            );
        result
    }

    pub unsafe fn call_get_hash_raw(&self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        let function_addr = self.external_constant(ExternalReference::orderedhashmap_gethash_raw());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result =
            cast!(
                self,
                self.call_c_function_with_2_cargs::<ExternalReference, HeapObject>(
                    function_addr.to_node_ptr(),
                    optional_3::from_value_2(type_tagged),
                    make_pair::<
                        Ptr<MachineType>,
                        Ptr<TNode<ExternalReference>>,
                        _,
                        _,
                        MachineType,
                        TNode<ExternalReference>,
                    >(type_ptr, isolate_ptr),
                    make_pair::<Ptr<MachineType>, Ptr<TNode<HeapObject>>, _, _, MachineType, TNode<HeapObject>>(
                        type_tagged,
                        key
                    )
                ),
                Smi
            );
        self.positive_smi_to_uint32(result)
    }

    pub unsafe fn get_hash(&self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_hash = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_receiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(TNode::from_t_node(self.is_js_receiver(key)), if_receiver, if_other, BranchHint::None);
        self.bind(if_receiver);
        var_hash.assign(self.load_js_receiver_identity_hash(cast!(self, key, HeapObject, JSReceiver), Ptr::null()));
        self.goto(done);
        self.bind(if_other);
        var_hash.assign(self.call_get_hash_raw(key));
        self.goto(done);
        self.bind(done);
        var_hash.value()
    }

    pub unsafe fn same_value_zero_smi(
        &self,
        key_smi: TNode<Smi>,
        candidate_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        // If the key is the same, we are done.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(candidate_key),
                TNode::from_t_node_smi(key_smi),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1012_VALUE.p() }),
            )),
            if_same,
            GotoHint::None,
        );
        // If the candidate key is smi, then it must be different (because
        // we already checked for equality above).
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(candidate_key))),
            if_not_same,
            GotoHint::None,
        );
        // If the candidate key is not smi, we still have to check if it is a
        // heap number with the same value.
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(cast!(
                self,
                candidate_key,
                Object,
                HeapObject
            ))),
            if_not_same,
            GotoHint::None,
        );
        let candidate_key_number = self.load_heap_number_value(cast!(self, candidate_key, Object, HeapObject));
        let key_number = self.smi_to_float64(key_smi);
        self.goto_if(TNode::from_t_node(self.float64_equal(candidate_key_number, key_number)), if_same, GotoHint::None);
        self.goto(if_not_same);
    }

    pub unsafe fn branch_if_map_iterator_protector_valid(
        &self,
        if_true: Ptr<CodeAssemblerLabel>,
        if_false: Ptr<CodeAssemblerLabel>,
    ) {
        let protector_cell = self.map_iterator_protector_constant();
        rt::dcheck!(is_property_cell_heap_object(
            CodeAssembler::isolate(self).heap_mut().map_iterator_protector().base
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.load_object_field(
                    TNode::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::from_t_node_smi(self.smi_constant_i32(Protectors::PROTECTOR_VALID)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }

    /// Check whether |iterable| is a JS_MAP_KEY_ITERATOR_TYPE or
    /// JS_MAP_VALUE_ITERATOR_TYPE object that is not partially consumed and still
    /// has original iteration behavior.
    pub unsafe fn branch_if_iterable_with_original_key_or_value_map_iterator(
        &self,
        iterator: TNode<Object>,
        context: TNode<Context>,
        if_true: Ptr<CodeAssemblerLabel>,
        if_false: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_key_or_value_iterator =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            extra_checks =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if iterator is a keys or values JSMapIterator.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(iterator))),
            if_false,
            GotoHint::None,
        );
        let iter_map = self.load_map(cast!(self, iterator, Object, HeapObject));
        let instance_type = self.load_map_instance_type(iter_map);
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            if_false,
            BranchHint::None,
        );
        self.bind(if_key_or_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = self.load_object_field(
            cast!(self, iterator, Object, HeapObject),
            offset_of!(JSCollectionIterator, index) as i32,
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_smi(self.smi_constant_i32(0)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_889_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        self.branch_if_map_iterator_protector_valid(extra_checks, if_false);
        self.bind(extra_checks);
        // Check if the iterator object has the original %MapIteratorPrototype%.
        let native_context = self.load_native_context(context);
        let initial_map_iter_proto = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let map_iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(iter_map));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(map_iter_proto),
                TNode::from_t_node_object(initial_map_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_522_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the original MapIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto =
            TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(self.load_map(map_iter_proto)));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(iter_proto),
                TNode::from_t_node_object(initial_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_428_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn branch_if_iterable_with_original_key_or_value_map_iterator(
    state: Ptr<CodeAssemblerState>,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: Ptr<CodeAssemblerLabel>,
    if_false: Ptr<CodeAssemblerLabel>,
) {
    rt::object!(assembler = CollectionsBuiltinsAssembler::construct(state));
    assembler.branch_if_iterable_with_original_key_or_value_map_iterator(iterable, context, if_true, if_false);
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn branch_if_set_iterator_protector_valid(
        &self,
        if_true: Ptr<CodeAssemblerLabel>,
        if_false: Ptr<CodeAssemblerLabel>,
    ) {
        let protector_cell = self.set_iterator_protector_constant();
        rt::dcheck!(is_property_cell_heap_object(
            CodeAssembler::isolate(self).heap_mut().set_iterator_protector().base
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.load_object_field(
                    TNode::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::from_t_node_smi(self.smi_constant_i32(Protectors::PROTECTOR_VALID)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1355_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }

    /// Check whether |iterable| is a JS_SET_TYPE or JS_SET_VALUE_ITERATOR_TYPE
    /// object that still has original iteration behavior. In case of the iterator,
    /// the iterator also must not have been partially consumed.
    pub unsafe fn branch_if_iterable_with_original_value_set_iterator(
        &self,
        iterable: TNode<Object>,
        context: TNode<Context>,
        if_true: Ptr<CodeAssemblerLabel>,
        if_false: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_set = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_value_iterator =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_protector =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_result = TypedCodeAssemblerVariable::<BoolT>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(iterable))),
            if_false,
            GotoHint::None,
        );
        let iterable_map = self.load_map(cast!(self, iterable, Object, HeapObject));
        let instance_type = self.load_map_instance_type(iterable_map);
        self.goto_if(
            TNode::from_t_node(
                self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::JS_SET_TYPE as i32,
                ),
            ),
            if_set,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_value_iterator,
            if_false,
            BranchHint::None,
        );
        self.bind(if_set);
        // Check if the set object has the original Set prototype.
        let initial_set_proto = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(self.load_native_context(context)),
            ContextField::INITIAL_SET_PROTOTYPE_INDEX as i32,
        );
        let set_proto = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(iterable_map));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(set_proto),
                TNode::from_t_node_object(initial_set_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1518_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        self.goto(check_protector);
        self.bind(if_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = self.load_object_field(
            cast!(self, iterable, Object, HeapObject),
            offset_of!(JSCollectionIterator, index) as i32,
        );
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_smi(self.smi_constant_i32(0)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1817_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the iterator object has the original SetIterator prototype.
        let native_context = self.load_native_context(context);
        let initial_set_iter_proto = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let set_iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(iterable_map));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(set_iter_proto),
                TNode::from_t_node_object(initial_set_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_354_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the original SetIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto =
            TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(self.load_map(set_iter_proto)));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(iter_proto),
                TNode::from_t_node_object(initial_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1176_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        self.goto(check_protector);
        self.bind(check_protector);
        self.branch_if_set_iterator_protector_valid(if_true, if_false);
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn branch_if_iterable_with_original_value_set_iterator(
    state: Ptr<CodeAssemblerState>,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: Ptr<CodeAssemblerLabel>,
    if_false: Ptr<CodeAssemblerLabel>,
) {
    rt::object!(assembler = CollectionsBuiltinsAssembler::construct(state));
    assembler.branch_if_iterable_with_original_value_set_iterator(iterable, context, if_true, if_false);
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// A helper function to help extract the {table} from either a Set or
    /// SetIterator. The function has a side effect of marking the
    /// SetIterator (if SetIterator is passed) as exhausted.
    pub unsafe fn set_or_set_iterator_to_set(&self, iterable: TNode<Object>) -> TNode<OrderedHashSet> {
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashSet>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashSet>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_set = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_iterator =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let instance_type = self.load_instance_type(cast!(self, iterable, Object, HeapObject));
        self.branch_integral_t(
            TNode::from_t_node(
                self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::JS_SET_TYPE as i32,
                ),
            ),
            if_set,
            if_iterator,
            BranchHint::None,
        );
        self.bind(if_set);
        // {iterable} is a JSSet.
        var_table.assign(self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
            cast!(self, iterable, Object, HeapObject),
            self.get_table_offset(BaseCollectionsAssemblerVariant::Set),
        ));
        self.goto(done);
        self.bind(if_iterator);
        // {iterable} is a JSSetIterator.
        // Transition the {iterable} table if necessary.
        let iterator = cast!(self, iterable, Object, JSSetIterator);
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = self.transition_and_update_js_set_iterator(iterator);
        Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t.p());
        var_table.assign(table);
        // Set the {iterable} to exhausted if it's an iterator.
        self.store_object_field_root(
            TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashSet,
        );
        let number_of_elements = self.load_and_untag_positive_smi_object_field(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
            offset_of!(JSCollectionIterator, index) as i32,
            self.smi_tag(number_of_elements),
        );
        self.goto(done);
        self.bind(done);
        var_table.value()
    }

    /// Create a JSArray with PACKED_ELEMENTS kind from a Map.prototype.keys() or
    /// Map.prototype.values() iterator. The iterator is assumed to satisfy
    /// IterableWithOriginalKeyOrValueMapIterator. This function will skip the
    /// iterator and iterate directly on the underlying hash table. In the end it
    /// will update the state of the iterator to 'exhausted'.
    pub unsafe fn map_iterator_to_list(
        &self,
        context: TNode<Context>,
        iterator: TNode<JSMapIterator>,
    ) -> TNode<JSArray> {
        // Transition the {iterator} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = self.transition_and_update_js_map_iterator(iterator);
        Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t.p());
        let size_smi = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        let size = self.positive_smi_untag(size_smi);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let array_map = self.load_js_array_elements_map_elements_kind(kind, self.load_native_context(context));
        let array = self.allocate_js_array_int_ptr_t(
            kind,
            array_map,
            size,
            size_smi,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let elements = cast!(self, self.load_elements(TNode::from_t_node_js_array(array)), FixedArrayBase, FixedArray);
        let first_element_offset: i32 = 7;
        let first_to_element_offset = self.element_offset_from_index::<IntPtrT>(self.int_ptr_constant(0), kind, 0);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.int_ptr_add(first_to_element_offset, self.int_ptr_constant(first_element_offset as isize)),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(index, self.base_code_assembler.p())
        );
        let vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_index.cast(), var_offset.cast()]),
            self.zone(),
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_index.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            continue_loop = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_key = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_value = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        self.bind(loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t_2 = self.next_skip_hash_table_holes::<_, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }>(table, var_index.value(), done);
        Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), cur_index.p())).assign_js_any(t_2.p());
        // Decide to write key or value.
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(
                    self.load_instance_type(TNode::<HeapObject>::from_t_node_js_map_iterator(iterator)),
                ),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            write_key,
            write_value,
            BranchHint::None,
        );
        self.bind(write_key);
        self.store_with_value(elements.to_node_ptr(), var_offset.value().to_node_ptr(), entry_key.to_node_ptr());
        self.goto(continue_loop);
        self.bind(write_value);
        let entry_value = TNode::<Object>::from_t_node_smi_union_object_2(
            self.unsafe_load_value_from_ordered_hash_map_entry(table, entry_start_position),
        );
        self.store_with_value(elements.to_node_ptr(), var_offset.value().to_node_ptr(), entry_value.to_node_ptr());
        self.goto(continue_loop);
        self.bind(continue_loop);
        // Increment the array offset and continue the loop to the next entry.
        var_index.assign(cur_index);
        var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(TAGGED_SIZE as isize)));
        self.goto(loop_);
        self.bind(done);
        // Set the {iterator} to exhausted.
        self.store_object_field_root(
            TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashMap,
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
            offset_of!(JSCollectionIterator, index) as i32,
            self.smi_tag(var_index.value()),
        );
        self.unchecked_cast_t_node::<JSArray, JSArray>(array)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapIteratorToList(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapIteratorToListAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapIteratorToList".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1121,
        );
        assembler.emit_builtin_prolog(builtin::MapIteratorToList);
        assembler.generate_map_iterator_to_list_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapIteratorToListAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapIteratorToListAssembler {
    pub unsafe fn generate_map_iterator_to_list_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_63::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1729_VALUE.p() }),
        );
        let iterator = self.parameter::<JSMapIterator>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_63::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_911_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array(self.map_iterator_to_list(context, iterator)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_ITERATOR_TO_LIST_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_63,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorToListAssemblerVtable {
    pub destroy: unsafe fn(*mut MapIteratorToListAssembler),
    pub delete: unsafe fn(*mut MapIteratorToListAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapIteratorToListAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapIteratorToListAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapIteratorToListAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapIteratorToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapIteratorToListAssembler) { MapIteratorToListAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_ITERATOR_TO_LIST_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapIteratorToListAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapIteratorToListAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Create a JSArray with PACKED_ELEMENTS kind from a Set.prototype.keys() or
    /// Set.prototype.values() iterator, or a Set. The |iterable| is assumed to
    /// satisfy IterableWithOriginalValueSetIterator. This function will skip the
    /// iterator and iterate directly on the underlying hash table. In the end, if
    /// |iterable| is an iterator, it will update the state of the iterator to
    /// 'exhausted'.
    pub unsafe fn set_or_set_iterator_to_list(
        &self,
        context: TNode<Context>,
        iterable: TNode<HeapObject>,
    ) -> TNode<JSArray> {
        let table = self.set_or_set_iterator_to_set(TNode::from_t_node_heap_object(iterable));
        let size_smi = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        let size = self.positive_smi_untag(size_smi);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let array_map = self.load_js_array_elements_map_elements_kind(kind, self.load_native_context(context));
        let array = self.allocate_js_array_int_ptr_t(
            kind,
            array_map,
            size,
            size_smi,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let elements = cast!(self, self.load_elements(TNode::from_t_node_js_array(array)), FixedArrayBase, FixedArray);
        let first_element_offset: i32 = 7;
        let first_to_element_offset = self.element_offset_from_index::<IntPtrT>(self.int_ptr_constant(0), kind, 0);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.int_ptr_add(first_to_element_offset, self.int_ptr_constant(first_element_offset as isize)),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_index.cast(), var_offset.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        self.bind(loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t = self.next_skip_hash_table_holes::<_, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }>(table, var_index.value(), done);
        Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), cur_index.p())).assign_js_any(t.p());
        self.store_with_value(elements.to_node_ptr(), var_offset.value().to_node_ptr(), entry_key.to_node_ptr());
        var_index.assign(cur_index);
        var_offset.assign(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(TAGGED_SIZE as isize)));
        self.goto(loop_);
        self.bind(done);
        self.unchecked_cast_t_node::<JSArray, JSArray>(array)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetOrSetIteratorToList(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetOrSetIteratorToListAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetOrSetIteratorToList".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1172,
        );
        assembler.emit_builtin_prolog(builtin::SetOrSetIteratorToList);
        assembler.generate_set_or_set_iterator_to_list_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrSetIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetOrSetIteratorToListAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetOrSetIteratorToListAssembler {
    pub unsafe fn generate_set_or_set_iterator_to_list_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_65::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2027_VALUE.p() }),
        );
        let object = self.parameter::<HeapObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_65::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_895_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array(self.set_or_set_iterator_to_list(context, object)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_65,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_OR_SET_ITERATOR_TO_LIST_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrSetIteratorToListAssemblerVtable {
    pub destroy: unsafe fn(*mut SetOrSetIteratorToListAssembler),
    pub delete: unsafe fn(*mut SetOrSetIteratorToListAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetOrSetIteratorToListAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut SetOrSetIteratorToListAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetOrSetIteratorToListAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetOrSetIteratorToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetOrSetIteratorToListAssembler) { SetOrSetIteratorToListAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_OR_SET_ITERATOR_TO_LIST_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<SetOrSetIteratorToListAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SetOrSetIteratorToListAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn compute_unseeded_hash(&self, key: TNode<IntPtrT>) -> TNode<Word32T> {
        // Must match v8::base::hash32 followed by the SMI_HASH_MASK mask (i.e. the
        // body of smi_hash32 in utils.h). We use rapidhash "mum" on 64-bit targets;
        // on 32-bit targets the Turboshaft ia32 backend has no 64-bit integer
        // instruction selection, so we keep Wang's 32-bit mixer.

        let k = self.change_uint32_to_uint64(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(key)));
        let a = self.word64_xor(k, self.uint64_constant(RAPIDHASH_SECRET1));
        let b = self.word64_xor(k, self.uint64_constant(RAPIDHASH_SECRET2));
        let lo = self.uint64_mul(a, b);
        let hi = self.uint64_mul_high(a, b);
        let hash = self.truncate_word64_to_word32(TNode::<Word64T>::from_t_node_uint64_t(self.word64_xor(lo, hi)));
        self.word32_and_2_word32_ts(hash, TNode::from_t_node_int32_t(self.int32_constant(SMI_HASH_MASK as i32)))
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForSmiKeyClosure<CollectionType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub smi_key: Ptr<TNode<Smi>>,
    pub _of: PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForSmiKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        &self,
        other_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        self.this_.same_value_zero_smi(*self.smi_key, other_key, if_same, if_not_same);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForStringKeyClosure<CollectionType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub key_tagged: Ptr<TNode<String>>,
    pub _of: PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForStringKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        &self,
        other_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) where
        CollectionType: CallValue,
    {
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.tagged_equal(
                TNode::from_t_node_string(*self.key_tagged),
                TNode::from_t_node_object(other_key),
                SourceLocation::current(source_location { __ptr: <CollectionType as CallValue>::value().p() }),
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

pub trait CallValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub key_float: Ptr<TNode<Float64T>>,
    pub _of: PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        &self,
        other_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        self.this_.same_value_zero_heap_number(*self.key_float, other_key, if_same, if_not_same);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub key_big_int: Ptr<TNode<BigInt>>,
    pub _of: PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        &self,
        other_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        self.this_.same_value_zero_bigint(*self.key_big_int, other_key, if_same, if_not_same);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForOtherKeyClosure<CollectionType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub key_heap_object: Ptr<TNode<HeapObject>>,
    pub _of: PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForOtherKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        &self,
        other_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) where
        CollectionType: CallValue_2,
    {
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.tagged_equal(
                TNode::from_t_node_heap_object(*self.key_heap_object),
                TNode::from_t_node_object(other_key),
                SourceLocation::current(source_location { __ptr: <CollectionType as CallValue_2>::value().p() }),
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

pub trait CallValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Specialization for bigints.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn same_value_zero_bigint(
        &self,
        key: TNode<BigInt>,
        candidate_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(candidate_key))),
            if_not_same,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_bigint(cast!(self, candidate_key, Object, HeapObject))),
            if_not_same,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.call_runtime_object_t_node::<Object, BigInt>(
                    FunctionId::BigIntEqualToBigInt,
                    TNode::from_t_node_smi(self.no_context_constant()),
                    key,
                    candidate_key,
                )),
                TNode::from_t_node_true_read_only(self.true_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1670_VALUE.p() }),
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }

    /// Specialization for heap numbers.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn same_value_zero_heap_number(
        &self,
        key_float: TNode<Float64T>,
        candidate_key: TNode<Object>,
        if_same: Ptr<CodeAssemblerLabel>,
        if_not_same: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisnan =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(candidate_key))),
            if_smi,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(cast!(
                self,
                candidate_key,
                Object,
                HeapObject
            ))),
            if_not_same,
            GotoHint::None,
        );
        // {candidate_key} is a heap number.
        let candidate_float = self.load_heap_number_value(cast!(self, candidate_key, Object, HeapObject));
        self.goto_if(TNode::from_t_node(self.float64_equal(key_float, candidate_float)), if_same, GotoHint::None);
        // same_value_zero needs to treat NaNs as equal. First check if {key_float}
        // is NaN.
        self.branch_if_float64_is_nan(key_float, if_keyisnan, if_not_same);
        self.bind(if_keyisnan);
        // Return true iff {candidate_key} is NaN.
        self.branch_integral_t(
            TNode::from_t_node(self.float64_equal(candidate_float, candidate_float)),
            if_not_same,
            if_same,
            BranchHint::None,
        );
        self.bind(if_smi);
        let candidate_float = self.smi_to_float64(cast!(self, candidate_key, Object, Smi));
        self.branch_integral_t(
            TNode::from_t_node(self.float64_equal(key_float, candidate_float)),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn OrderedHashTableHealIndex(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = OrderedHashTableHealIndexAssembler::construct(state));
        state.set_initial_debug_information(
            c"OrderedHashTableHealIndex".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1322,
        );
        assembler.emit_builtin_prolog(builtin::OrderedHashTableHealIndex);
        assembler.generate_ordered_hash_table_heal_index_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHealIndexAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(OrderedHashTableHealIndexAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl OrderedHashTableHealIndexAssembler {
    pub unsafe fn generate_ordered_hash_table_heal_index_impl(&self) {
        let table = self.parameter::<HeapObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_53::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_359_VALUE.p() }),
        );
        let index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_53::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_447_VALUE.p() }),
        );
        rt::object!(
            return_index =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_zero =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if we need to update the {index}.
        self.goto_if_not(
            TNode::from_t_node(self.smi_less_than(self.smi_constant_i32(0), index)),
            return_zero,
            GotoHint::None,
        );
        // Check if the {table} was cleared.
        const {
            assert!(
                offset_of!(FixedArray, flexible_array_member_data) as i32
                    + (OrderedHashMap::PREFIX_SIZE + 1) * ELEMENT_SIZE
                    == offset_of!(FixedArray, flexible_array_member_data) as i32
                        + (OrderedHashSet::PREFIX_SIZE + 1) * ELEMENT_SIZE
            )
        };
        let number_of_deleted_elements = self.load_and_untag_to_word32_object_field(
            table,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<{ OrderedHashMap::PREFIX_SIZE }>(
            ),
        );
        const { assert!(CLEARED_TABLE_SENTINEL == CLEARED_TABLE_SENTINEL) };
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(number_of_deleted_elements),
                TNode::from_t_node_int32_t(self.int32_constant(CLEARED_TABLE_SENTINEL)),
            )),
            return_zero,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_i = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.int32_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_index = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(index, self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_i.cast(), var_index.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        self.bind(loop_);
        let i = var_i.value();
        self.goto_if_not(
            TNode::from_t_node(self.int32_less_than(
                TNode::from_t_node_int32_t(i),
                TNode::from_t_node_int32_t(number_of_deleted_elements),
            )),
            return_index,
            GotoHint::None,
        );
        let removed_index = cast!(
            self,
            self.load_fixed_array_element_t_node_uint_ptr_t(
                cast!(self, table, HeapObject, FixedArray),
                self.change_uint32_to_word(TNode::from_t_node_int32_t(i)),
                OrderedHashTable::<OrderedHashMap, 2>::removed_holes_index().wrapping_mul(TAGGED_SIZE),
                CheckBounds::Always
            ),
            Object,
            Smi
        );
        self.goto_if(
            TNode::from_t_node(self.smi_greater_than_or_equal(removed_index, index)),
            return_index,
            GotoHint::None,
        );
        self.decrement(var_index, 1);
        var_i.assign(self.int32_add(var_i.value(), self.int32_constant(1)));
        self.goto(loop_);
        self.bind(return_index);
        self.return_(TNode::from_t_node_smi(var_index.value()));
        self.bind(return_zero);
        self.return_(TNode::from_t_node_smi(self.smi_constant_i32(0)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(ORDERED_HASH_TABLE_HEAL_INDEX_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_53,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHealIndexAssemblerVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableHealIndexAssembler),
    pub delete: unsafe fn(*mut OrderedHashTableHealIndexAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut OrderedHashTableHealIndexAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut OrderedHashTableHealIndexAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut OrderedHashTableHealIndexAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for OrderedHashTableHealIndexAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrderedHashTableHealIndexAssembler) {
        OrderedHashTableHealIndexAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static ORDERED_HASH_TABLE_HEAL_INDEX_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableHealIndexAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableHealIndexAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionAndUpdateClosure<IteratorType, TableType> {
    pub this_: Ptr<CollectionsBuiltinsAssembler>,
    pub iterator: TNode<IteratorType>,
    pub _of: PhantomData<(IteratorType, TableType)>,
}

#[cfg(feature = "builtins")]
rt::forward!(TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap> as CallWithTable<OrderedHashMap>: call(&self, table: TNode<OrderedHashMap>, index: TNode<IntPtrT>) = Self::call);
#[cfg(feature = "builtins")]
rt::forward!(TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet> as CallWithTable<OrderedHashSet>: call(&self, table: TNode<OrderedHashSet>, index: TNode<IntPtrT>) = Self::call);

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn transition_ordered_hash_set_no_update(
        &self,
        table_arg: TNode<OrderedHashSet>,
        index_arg: TNode<IntPtrT>,
    ) -> TorqueStructOrderedHashSetIndexPair {
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        {
            rt::scoped!(function_39, t = rt::function!(|_: *mut TNode<OrderedHashSet>, _: *mut TNode<IntPtrT>| {}));
            let mut t_2 = self.transition::<_, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 }, 1, { OrderedHashSet::PREFIX_SIZE }>(table_arg, index_arg, t.p());
            Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t_2.p());
        }
        TorqueStructOrderedHashSetIndexPair { table, index }
    }
}

pub trait NumberOfElementsOffset: Sized {
    unsafe fn number_of_elements_offset() -> i32;
}

pub trait NextSkipHashTableHolesValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn next_key_value_index_tuple_unmodified_table(
        &self,
        table: TNode<OrderedHashMap>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = self
            .next_skip_hash_table_holes_int32_t::<_, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, 2>(
                table,
                number_of_buckets,
                used_capacity,
                index,
                if_end,
            );
        Ptr::to(&mut tie_with_3_args(key.p(), entry_start_position.p(), next_index.p())).assign_js_any(t.p());
        let value = cast!(
            self,
            self.unsafe_load_value_from_ordered_hash_map_entry(table, entry_start_position),
            UnionStringArrayList,
            JSAny
        );
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn next_key_value_index_tuple(
        &self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        if_end: Ptr<CodeAssemblerLabel>,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = self.next_skip_hash_table_holes::<_, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }>(table, index, if_end);
        Ptr::to(&mut tie_with_3_args(key.p(), entry_start_position.p(), next_index.p())).assign_js_any(t.p());
        let value = cast!(
            self,
            self.unsafe_load_value_from_ordered_hash_map_entry(table, entry_start_position),
            UnionStringArrayList,
            JSAny
        );
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn load_table(&self, receiver: TNode<JSMap>) -> TNode<OrderedHashMap> {
        self.load_object_field_as::<OrderedHashMap, MachineTypeOf_2<OrderedHashMap>>(
            TNode::from_t_node_js_map(receiver),
            offset_of!(JSMap, base.table) as i32,
        )
    }

    pub unsafe fn table_get_if_exists(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        if_found: Ptr<CodeAssemblerLabel>,
        if_not_found: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSAny> {
        let index = cast!(
            self,
            self.call_builtin_with_2_args::<Object, OrderedHashMap, Object>(
                builtin::FindOrderedHashMapEntry,
                TNode::from_t_node_context(context),
                table,
                key
            ),
            Object,
            Smi
        );
        rt::object!(
            if_found_internal =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.smi_greater_than_or_equal(index, self.smi_constant_i32(0))),
            if_found_internal,
            if_not_found,
            BranchHint::None,
        );
        self.bind(if_found_internal);
        let res = cast!(
            self,
            self.load_value_from_ordered_hash_map_entry(table, self.smi_untag(index), CheckBounds::Always),
            UnionStringArrayList,
            JSAny
        );
        self.goto(if_found);
        res
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGet(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeGetAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeGet".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1609,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeGet);
        assembler.generate_map_prototype_get_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeGetAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeGetAssembler {
    pub unsafe fn generate_map_prototype_get_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_566_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_613_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1236_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.get".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSMap);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let res = TNode::<Object>::from_t_node_js_any(self.table_get_if_exists(
            context,
            receiver,
            self.load_table(receiver),
            TNode::from_t_node_js_any(key),
            if_found,
            if_not_found,
        ));
        self.bind(if_found);
        self.return_(res);
        self.bind(if_not_found);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeGetAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeGetAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeGetAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeGetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetAssembler) { MapPrototypeGetAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeGetAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeHas(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeHasAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeHas".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1629,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeHas);
        assembler.generate_map_prototype_has_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeHasAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeHasAssembler {
    pub unsafe fn generate_map_prototype_has_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1938_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1520_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1321_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.has".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSMap);
        let table = self.load_table(receiver);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.table_has_key(TNode::from_t_node_context(context), table, key)),
            if_found,
            if_not_found,
            BranchHint::None,
        );
        self.bind(if_found);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_not_found);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeHasAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeHasAssembler),
    pub delete: unsafe fn(*mut MapPrototypeHasAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeHasAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeHasAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeHasAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeHasAssembler) { MapPrototypeHasAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeHasAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn table_has_key(
        &self,
        context: TNode<Object>,
        table: TNode<OrderedHashMap>,
        key: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let index = cast!(
            self,
            self.call_builtin_with_2_args::<Object, OrderedHashMap, JSAny>(
                builtin::FindOrderedHashMapEntry,
                context,
                table,
                key
            ),
            Object,
            Smi
        );
        self.smi_greater_than_or_equal(index, self.smi_constant_i32(0))
    }

    /// Normalizes -0 to +0.
    pub unsafe fn normalize_number_key(&self, key: TNode<JSAny>) -> TNode<JSAny> {
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            result = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(key, self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(key))), done, GotoHint::None);
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsHeapNumber(cast!(self, key, JSAny, HeapObject)),
            ),
            done,
            GotoHint::None,
        );
        let number = self.load_heap_number_value(cast!(self, key, JSAny, HeapObject));
        self.goto_if_not(
            TNode::from_t_node(self.float64_equal(number, self.float64_constant(0.0))),
            done,
            GotoHint::None,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        result.assign(TNode::<JSAny>::from_t_node_smi(self.smi_constant_i32(0)));
        self.goto(done);
        self.bind(done);
        result.value()
    }

    pub unsafe fn table_set(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        key: Ptr<TypedCodeAssemblerVariable<JSAny>>,
        value: TNode<JSAny>,
    ) {
        rt::scoped!(
            function_3<TNode<OrderedHashMap>>,
            grow = rt::function!(move || -> TNode<OrderedHashMap> {
                self.call_runtime_with_arg_2::<Object, JSMap>(
                    FunctionId::MapGrow,
                    TNode::from_t_node_context(context),
                    receiver,
                );
                self.load_table(receiver)
            })
        );
        rt::scoped!(
            function_38,
            store_at_new_entry =
                rt::function!(move |tbl: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let tbl = *tbl;
                    let entry_start = *entry_start;
                    self.unsafe_store_key_value_in_ordered_hash_map_entry(
                        tbl,
                        TNode::from_t_node_js_any(key.value()),
                        TNode::from_t_node_js_any(value),
                        entry_start,
                    );
                })
        );
        rt::scoped!(
            function_38,
            store_at_existing_entry =
                rt::function!(move |tbl: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let tbl = *tbl;
                    let entry_start = *entry_start;
                    self.unsafe_store_value_in_ordered_hash_map_entry(
                        tbl,
                        TNode::from_t_node_js_any(value),
                        entry_start,
                    );
                })
        );
        self.add_to_ordered_hash_table::<_, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 }, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(table, key, grow.p(), store_at_new_entry.p(), store_at_existing_entry.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeSet(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeSetAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeSet".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1788,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeSet);
        assembler.generate_map_prototype_set_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeSetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeSetAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeSetAssembler {
    pub unsafe fn generate_map_prototype_set_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1961_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1764_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2049_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1218_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.set".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSMap);
        self.table_set(context, receiver, self.load_table(receiver), key, value);
        self.return_(TNode::from_t_node_js_map(receiver));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeSetAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeSetAssembler),
    pub delete: unsafe fn(*mut MapPrototypeSetAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeSetAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeSetAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeSetAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeSetAssembler) { MapPrototypeSetAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeSetAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeGetOrInsertAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeGetOrInsert".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1804,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeGetOrInsert);
        assembler.generate_map_prototype_get_or_insert_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeGetOrInsertAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssembler {
    pub unsafe fn generate_map_prototype_get_or_insert_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1876_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_574_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsert".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSMap);
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            res = TypedCodeAssemblerVariable::<JSAny>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::scoped!(
            function_3<TNode<OrderedHashMap>>,
            grow = rt::function!(move || -> TNode<OrderedHashMap> {
                self.call_runtime_with_arg_2::<Object, JSMap>(
                    FunctionId::MapGrow,
                    TNode::from_t_node_context(context),
                    receiver,
                );
                self.load_table(receiver)
            })
        );
        rt::scoped!(
            function_38,
            store_at_new_entry =
                rt::function!(move |tbl: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let tbl = *tbl;
                    let entry_start = *entry_start;
                    self.unsafe_store_key_value_in_ordered_hash_map_entry(
                        tbl,
                        TNode::from_t_node_js_any(key.value()),
                        TNode::from_t_node_js_any(value),
                        entry_start,
                    );
                    res.assign(value);
                })
        );
        rt::scoped!(
            function_38,
            load_at_existing_entry =
                rt::function!(move |tbl: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let tbl = *tbl;
                    let entry_start = *entry_start;
                    res.assign(cast!(
                        self,
                        self.load_value_from_ordered_hash_map_entry(tbl, entry_start, CheckBounds::Always),
                        UnionStringArrayList,
                        JSAny
                    ));
                })
        );
        self.add_to_ordered_hash_table::<OrderedHashMap, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 }, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(self.load_table(receiver), key, grow.p(), store_at_new_entry.p(), load_at_existing_entry.p());
        self.return_(TNode::from_t_node_js_any(res.value()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetOrInsertAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetOrInsertAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeGetOrInsertAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut MapPrototypeGetOrInsertAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeGetOrInsertAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeGetOrInsertAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetOrInsertAssembler) { MapPrototypeGetOrInsertAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapPrototypeGetOrInsertAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MapPrototypeGetOrInsertAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeGetOrInsertComputedAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeGetOrInsertComputed".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1842,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeGetOrInsertComputed);
        assembler.generate_map_prototype_get_or_insert_computed_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertComputedAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeGetOrInsertComputedAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn generate_map_prototype_get_or_insert_computed_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1180_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_646_VALUE.p() }),
        );
        let callback = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Callbackfn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1022_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_197_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsertComputed".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSMap);
        self.throw_if_not_callable(
            context,
            TNode::from_t_node_js_any(callback),
            c"Map.prototype.getOrInsertComputed".p(),
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let res = TNode::<Object>::from_t_node_js_any(self.table_get_if_exists(
            context,
            receiver,
            self.load_table(receiver),
            TNode::from_t_node_js_any(key.value()),
            if_found,
            if_not_found,
        ));
        self.bind(if_found);
        self.return_(res);
        self.bind(if_not_found);
        key.assign(self.normalize_number_key(key.value()));
        let value = self.call_js_any_with_arg::<JSAny, JSAny>(
            context,
            callback,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            key.value(),
        );
        // NOTE: The Map may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        self.table_set(context, receiver, self.load_table(receiver), key, value);
        self.return_(TNode::from_t_node_js_any(value));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertComputedAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeGetOrInsertComputedAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeGetOrInsertComputedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetOrInsertComputedAssembler) {
        MapPrototypeGetOrInsertComputedAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapPrototypeGetOrInsertComputedAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MapPrototypeGetOrInsertComputedAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Store payload (key, value, or both) in {table} at {entry}. Does not connect
    /// the bucket chain and update the bucket head.
    pub unsafe fn store_value_in_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ordered_hash_map(table),
            entry_start,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            TAGGED_SIZE.wrapping_mul(
                OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index()
                    .wrapping_add(OrderedHashMap::VALUE_OFFSET),
            ),
            check_bounds,
        );
    }

    pub unsafe fn store_key_value_in_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ordered_hash_map(table),
            entry_start,
            key,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            TAGGED_SIZE.wrapping_mul(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index()),
            check_bounds,
        );
        self.store_value_in_ordered_hash_map_entry(table, value, entry_start, check_bounds);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeDelete(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MapPrototypeDeleteAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeDelete".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            1989,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeDelete);
        assembler.generate_map_prototype_delete_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeDeleteAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeDeleteAssembler {
    pub unsafe fn generate_map_prototype_delete_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1299_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_856_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_MAP_TYPE, c"Map.prototype.delete".p());
        let table = self.load_object_field_as::<OrderedHashMap, MachineTypeOf_2<OrderedHashMap>>(
            cast!(self, receiver, Object, HeapObject),
            offset_of!(JSMap, base.table) as i32,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            entry_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.try_lookup_ordered_hash_table_index::<OrderedHashMap, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(table, key, entry_start_position_or_hash, entry_found, not_found, TableLookupMode::Find);
        self.bind(not_found);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        self.bind(entry_found);
        // If we found the entry, mark the entry as deleted.
        self.store_key_value_in_ordered_hash_map_entry(
            table,
            TNode::from_t_node_hash_table_hole(self.hash_table_hole_constant()),
            TNode::from_t_node_hash_table_hole(self.hash_table_hole_constant()),
            entry_start_position_or_hash.value(),
            CheckBounds::Always,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = self.smi_sub(
            cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset()
                ),
                Object,
                Smi
            ),
            self.smi_constant_i32(1),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
            number_of_elements,
        );
        let number_of_deleted = self.smi_add(
            cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<
                        { OrderedHashMap::PREFIX_SIZE },
                    >()
                ),
                Object,
                Smi
            ),
            self.smi_constant_i32(1),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<{ OrderedHashMap::PREFIX_SIZE }>(
            ),
            number_of_deleted,
        );
        let number_of_buckets = cast!(
            self,
            self.load_fixed_array_element(
                TNode::from_t_node_ordered_hash_map(table),
                OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets_index::<{ OrderedHashMap::PREFIX_SIZE }>(),
                0
            ),
            Object,
            Smi
        );
        // If there fewer elements than #buckets / 2, shrink the table. The smallest
        // one can't shrink. It gets rid of the deleted elements when it is full.
        rt::object!(
            shrink = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(
                self.smi_equal(number_of_buckets, self.smi_constant_i32(INITIAL_CAPACITY / LOAD_FACTOR)),
            ),
            done,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.smi_less_than(self.smi_add(number_of_elements, number_of_elements), number_of_buckets),
            ),
            shrink,
            done,
            BranchHint::None,
        );
        self.bind(done);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(shrink);
        self.call_runtime_with_arg::<Object>(FunctionId::MapShrink, TNode::from_t_node_context(context), receiver);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_DELETE_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeDeleteAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeDeleteAssembler),
    pub delete: unsafe fn(*mut MapPrototypeDeleteAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeDeleteAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeDeleteAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeDeleteAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeDeleteAssembler) { MapPrototypeDeleteAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeDeleteAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeAdd(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetPrototypeAddAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeAdd".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2053,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeAdd);
        assembler.generate_set_prototype_add_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeAddAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeAddAssembler {
    pub unsafe fn generate_set_prototype_add_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_250_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1524_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"Set.prototype.add".p());
        rt::scoped!(
            function_3<TNode<OrderedHashSet>>,
            grow = rt::function!(move || -> TNode<OrderedHashSet> {
                self.call_runtime_with_arg::<Object>(
                    FunctionId::SetGrow,
                    TNode::from_t_node_context(context),
                    receiver,
                );
                self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
                    cast!(self, receiver, Object, HeapObject),
                    offset_of!(JSSet, base.table) as i32,
                )
            })
        );
        rt::scoped!(
            function_39,
            store_at_new_entry =
                rt::function!(move |table: *mut TNode<OrderedHashSet>, entry_start: *mut TNode<IntPtrT>| {
                    let table = *table;
                    let entry_start = *entry_start;
                    self.unsafe_store_key_in_ordered_hash_set_entry(
                        table,
                        TNode::from_t_node_js_any(key.value()),
                        entry_start,
                    );
                })
        );
        rt::scoped!(
            function_39,
            store_at_existing_entry = rt::function!(|_: *mut TNode<OrderedHashSet>, _: *mut TNode<IntPtrT>| {
                // If the entry was found, there is nothing to do.
            })
        );
        let table = self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
            cast!(self, receiver, Object, HeapObject),
            offset_of!(JSSet, base.table) as i32,
        );
        self.add_to_ordered_hash_table::<OrderedHashSet, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 }, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }>(table, key, grow.p(), store_at_new_entry.p(), store_at_existing_entry.p());
        self.return_(receiver);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeAddAssembler),
    pub delete: unsafe fn(*mut SetPrototypeAddAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeAddAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeAddAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeAddAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeAddAssembler) { SetPrototypeAddAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeAddAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeAddAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Adds an element to a set if the element is not already in the set.
    pub unsafe fn add_to_set_table(
        &self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<JSAny>,
        method_name: TNode<String>,
    ) -> TNode<OrderedHashSet> {
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        rt::scoped!(
            function_3<TNode<OrderedHashSet>>,
            grow = rt::function!(move || -> TNode<OrderedHashSet> {
                let new_table = Ptr::to(&mut self.cast_t_node::<Object>(
                    self.call_runtime_with_2_args_2::<Object, OrderedHashSet, String>(
                        FunctionId::OrderedHashSetGrow,
                        context,
                        table,
                        method_name,
                    ),
                    Ptr::new(rt::EMPTY.as_ptr()),
                ))
                .to_t_node::<OrderedHashSet>();
                // TODO(v8:13556): check if the table is updated and remove pointer to the
                // new table.
                new_table
            })
        );
        rt::scoped!(
            function_39,
            store_at_new_entry =
                rt::function!(move |table: *mut TNode<OrderedHashSet>, entry_start: *mut TNode<IntPtrT>| {
                    let table = *table;
                    let entry_start = *entry_start;
                    self.unsafe_store_key_in_ordered_hash_set_entry(
                        table,
                        TNode::from_t_node_js_any(key.value()),
                        entry_start,
                    );
                })
        );
        rt::scoped!(
            function_39,
            store_at_existing_entry = rt::function!(|_: *mut TNode<OrderedHashSet>, _: *mut TNode<IntPtrT>| {
                // If the entry was found, there is nothing to do.
            })
        );
        self.add_to_ordered_hash_table::<_, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 }, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }>(table, key, grow.p(), store_at_new_entry.p(), store_at_existing_entry.p())
    }

    pub unsafe fn store_key_in_ordered_hash_set_entry(
        &self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ordered_hash_set(table),
            entry_start,
            key,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            TAGGED_SIZE.wrapping_mul(OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index()),
            check_bounds,
        );
    }

    pub unsafe fn load_value_from_ordered_hash_map_entry(
        &self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<UnionStringArrayList> {
        cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(
                TNode::from_t_node_ordered_hash_map(table),
                entry,
                TAGGED_SIZE.wrapping_mul(
                    OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index()
                        .wrapping_add(OrderedHashMap::VALUE_OFFSET)
                ),
                check_bounds
            ),
            Object,
            UnionStringArrayList
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeDelete(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetPrototypeDeleteAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeDelete".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2142,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeDelete);
        assembler.generate_set_prototype_delete_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeDeleteAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeDeleteAssembler {
    pub unsafe fn generate_set_prototype_delete_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1621_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1536_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1765_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"Set.prototype.delete".p());
        // This check breaks a known exploitation technique. See crbug.com/1263462
        self.check_2(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!({
                    let key = key.p();
                    move || {
                        self.tagged_not_equal(
                            TNode::from_t_node_js_any(*key),
                            TNode::from_t_node_hash_table_hole(self.hash_table_hole_constant()),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1522_VALUE.p() }),
                        )
                    }
                }))
                .0,
            ),
            c"TaggedNotEqual(key, HashTableHoleConstant())".p(),
            initializer_list::new(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1497_VALUE.p() }),
        );
        let table = self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
            cast!(self, receiver, Object, HeapObject),
            offset_of!(JSMap, base.table) as i32,
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let number_of_elements = self.delete_from_set_table(TNode::from_t_node_context(context), table, key, not_found);
        let number_of_buckets = cast!(
            self,
            self.load_fixed_array_element(
                TNode::from_t_node_ordered_hash_set(table),
                OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                0
            ),
            Object,
            Smi
        );
        // If there fewer elements than #buckets / 2, shrink the table. The smallest
        // one can't shrink. It gets rid of the deleted elements when it is full.
        rt::object!(
            shrink = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(
                self.smi_equal(number_of_buckets, self.smi_constant_i32(INITIAL_CAPACITY / LOAD_FACTOR)),
            ),
            done,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.smi_less_than(self.smi_add(number_of_elements, number_of_elements), number_of_buckets),
            ),
            shrink,
            done,
            BranchHint::None,
        );
        self.bind(done);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(shrink);
        self.call_runtime_with_arg::<Object>(FunctionId::SetShrink, TNode::from_t_node_context(context), receiver);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(not_found);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_DELETE_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeDeleteAssembler),
    pub delete: unsafe fn(*mut SetPrototypeDeleteAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeDeleteAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeDeleteAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeDeleteAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeDeleteAssembler) { SetPrototypeDeleteAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeDeleteAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn delete_from_set_table(
        &self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<JSAny>,
        not_found: Ptr<CodeAssemblerLabel>,
    ) -> TNode<Smi> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            entry_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        self.try_lookup_ordered_hash_table_index::<_, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }>(table, key, entry_start_position_or_hash, entry_found, not_found, TableLookupMode::Find);
        self.bind(entry_found);
        // If we found the entry, mark the entry as deleted.
        self.store_key_in_ordered_hash_set_entry(
            table,
            TNode::from_t_node_hash_table_hole(self.hash_table_hole_constant()),
            entry_start_position_or_hash.value(),
            CheckBounds::Always,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = self.smi_sub(
            cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset()
                ),
                Object,
                Smi
            ),
            self.smi_constant_i32(1),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
            number_of_elements,
        );
        let number_of_deleted = self.smi_add(
            cast!(
                self,
                self.load_object_field(
                    TNode::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<
                        { OrderedHashSet::PREFIX_SIZE },
                    >()
                ),
                Object,
                Smi
            ),
            self.smi_constant_i32(1),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<{ OrderedHashSet::PREFIX_SIZE }>(
            ),
            number_of_deleted,
        );
        number_of_elements
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.entries
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeEntries(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        rt::object!(assembler = MapPrototypeEntriesAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeEntries".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2218,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeEntries);
        assembler.generate_map_prototype_entries_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeEntriesAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeEntriesAssembler {
    pub unsafe fn generate_map_prototype_entries_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_131_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1170_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_MAP_TYPE, c"Map.prototype.entries".p());
        self.return_(TNode::from_t_node_heap_object(self.allocate_js_collection_iterator_js_map_iterator(
            context,
            ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            cast!(self, receiver, Object, HeapObject),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-map.prototype.entries
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeEntriesAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeEntriesAssembler),
    pub delete: unsafe fn(*mut MapPrototypeEntriesAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeEntriesAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeEntriesAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeEntriesAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeEntriesAssembler) { MapPrototypeEntriesAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeEntriesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeEntriesAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-get-map.prototype.size
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetSize(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        rt::object!(assembler = MapPrototypeGetSizeAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeGetSize".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2228,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeGetSize);
        assembler.generate_map_prototype_get_size_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeGetSizeAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeGetSizeAssembler {
    pub unsafe fn generate_map_prototype_get_size_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1086_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1970_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_MAP_TYPE, c"get Map.prototype.size".p());
        let table = self.load_object_field_as::<OrderedHashMap, MachineTypeOf_2<OrderedHashMap>>(
            cast!(self, receiver, Object, HeapObject),
            offset_of!(JSMap, base.table) as i32,
        );
        self.return_(self.load_object_field(
            TNode::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetSizeAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetSizeAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetSizeAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeGetSizeAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeGetSizeAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeGetSizeAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeGetSizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetSizeAssembler) { MapPrototypeGetSizeAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetSizeAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeGetSizeAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.forEach
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeForEach(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        rt::object!(assembler = MapPrototypeForEachAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeForEach".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2239,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeForEach);
        assembler.generate_map_prototype_for_each_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeForEachAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeForEachAssembler {
    pub unsafe fn generate_map_prototype_for_each_impl(&self) {
        let method_name = c"Map.prototype.forEach".p();
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::JSActualArgumentsCount);
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1095_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.base.p(), argc));
        let receiver = args.get_receiver();
        let callback = args.get_optional_argument_value_i32(0);
        let this_arg = args.get_optional_argument_value_i32(1);
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(receiver),
            instance_types::JS_MAP_TYPE,
            method_name,
        );
        // Ensure that {callback} is actually callable.
        rt::object!(
            callback_not_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(callback))),
            callback_not_callable,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_callable(cast!(self, callback, JSAny, HeapObject))),
            callback_not_callable,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashMap>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashMap>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            >(
                cast!(
                    self,
                    self.load_object_field(
                        cast!(self, receiver, JSAny, HeapObject),
                        offset_of!(JSMap, base.table) as i32
                    ),
                    Object,
                    OrderedHashMap
                ),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_index.cast(), var_table.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = var_index.value();
        let mut table = var_table.value();
        {
            let table_2 = table;
            let index_2 = index;
            rt::scoped!(function_38, t = rt::function!(|_: *mut TNode<OrderedHashMap>, _: *mut TNode<IntPtrT>| {}));
            let mut t_2 = self.transition::<OrderedHashMap, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 }, 2, { OrderedHashMap::PREFIX_SIZE }>(table_2, index_2, t.p());
            Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t_2.p());
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t = self.next_skip_hash_table_holes::<OrderedHashMap, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }>(table, index, done_loop);
        Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), index.p())).assign_js_any(t.p());
        // Load the entry value as well.
        let entry_value = TNode::<Object>::from_t_node_smi_union_object_2(self.load_value_from_ordered_hash_map_entry(
            table,
            entry_start_position,
            CheckBounds::Always,
        ));
        // Invoke the {callback} passing the {entry_key}, {entry_value} and the
        // {receiver}.
        self.call_js_any_with_3_args::<JSAny, Object, JSAny, JSAny>(
            context,
            callback,
            this_arg,
            entry_value,
            entry_key,
            receiver,
        );
        // Continue with the next entry.
        var_index.assign(index);
        var_table.assign(table);
        self.goto(loop_);
        self.bind(done_loop);
        args.pop_and_return(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(callback_not_callable);
        self.call_runtime_with_arg_2::<Object, JSAny>(
            FunctionId::ThrowCalledNonCallable,
            TNode::from_t_node_context(context),
            callback,
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeForEachAssembler),
    pub delete: unsafe fn(*mut MapPrototypeForEachAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeForEachAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeForEachAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeForEachAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeForEachAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeForEachAssembler) { MapPrototypeForEachAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeForEachAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeForEachAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.keys
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeKeys(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        rt::object!(assembler = MapPrototypeKeysAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeKeys".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2300,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeKeys);
        assembler.generate_map_prototype_keys_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeKeysAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeKeysAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeKeysAssembler {
    pub unsafe fn generate_map_prototype_keys_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_740_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1980_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_MAP_TYPE, c"Map.prototype.keys".p());
        self.return_(TNode::from_t_node_heap_object(self.allocate_js_collection_iterator_js_map_iterator(
            context,
            ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32,
            cast!(self, receiver, Object, HeapObject),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_KEYS_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-map.prototype.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeKeysAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeKeysAssembler),
    pub delete: unsafe fn(*mut MapPrototypeKeysAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeKeysAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeKeysAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeKeysAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeKeysAssembler) { MapPrototypeKeysAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_KEYS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeKeysAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeKeysAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.values
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeValues(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-map.prototype.values
        rt::object!(assembler = MapPrototypeValuesAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapPrototypeValues".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2309,
        );
        assembler.emit_builtin_prolog(builtin::MapPrototypeValues);
        assembler.generate_map_prototype_values_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapPrototypeValuesAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapPrototypeValuesAssembler {
    pub unsafe fn generate_map_prototype_values_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1481_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1569_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_MAP_TYPE, c"Map.prototype.values".p());
        self.return_(TNode::from_t_node_heap_object(self.allocate_js_collection_iterator_js_map_iterator(
            context,
            ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
            cast!(self, receiver, Object, HeapObject),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_PROTOTYPE_VALUES_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-map.prototype.values
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeValuesAssemblerVtable {
    pub destroy: unsafe fn(*mut MapPrototypeValuesAssembler),
    pub delete: unsafe fn(*mut MapPrototypeValuesAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapPrototypeValuesAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut MapPrototypeValuesAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapPrototypeValuesAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeValuesAssembler) { MapPrototypeValuesAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_VALUES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeValuesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MapPrototypeValuesAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    #[cfg(feature = "builtins")]
    pub unsafe fn MapIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        rt::object!(assembler = MapIteratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"MapIteratorPrototypeNext".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2319,
        );
        assembler.emit_builtin_prolog(builtin::MapIteratorPrototypeNext);
        assembler.generate_map_iterator_prototype_next_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(MapIteratorPrototypeNextAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl MapIteratorPrototypeNextAssembler {
    pub unsafe fn generate_map_iterator_prototype_next_impl(&self) {
        let method_name = c"Map Iterator.prototype.next".p();
        let maybe_receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1796_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_228_VALUE.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSMapIterator.
        rt::object!(
            if_receiver_valid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_receiver_invalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_receiver))),
            if_receiver_invalid,
            GotoHint::None,
        );
        let receiver_instance_type = self.load_instance_type(cast!(self, maybe_receiver, Object, HeapObject));
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            BranchHint::None,
        );
        self.bind(if_receiver_invalid);
        self.throw_type_error_object(
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional_3::from_value_3::<_, String>(self.string_constant(method_name)),
            optional_3::from_value_2(maybe_receiver),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(if_receiver_valid);
        let receiver = cast!(self, maybe_receiver, Object, JSMapIterator);
        // Check if the {receiver} is exhausted.
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(self.true_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            return_value = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_done.cast(), var_value.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_entry =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = self.transition_and_update_js_map_iterator(receiver);
        Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t.p());
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_2 = self.next_skip_hash_table_holes::<OrderedHashMap, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }>(table, index, return_end);
            Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), index.p())).assign_js_any(t_2.p());
        }
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::<HeapObject>::from_t_node_js_map_iterator(receiver),
            offset_of!(JSCollectionIterator, index) as i32,
            self.smi_tag(index),
        );
        var_value.assign(entry_key);
        var_done.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        // Check how to return the {key} (depending on {receiver} type).
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            return_value,
            GotoHint::None,
        );
        var_value.assign(TNode::<Object>::from_t_node_smi_union_object_2(self.load_value_from_ordered_hash_map_entry(
            table,
            entry_start_position,
            CheckBounds::Always,
        )));
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            BranchHint::None,
        );
        self.bind(return_entry);
        let result = self.allocate_js_iterator_result_for_entry(context, entry_key, var_value.value());
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(return_value);
        let result = self.allocate_js_iterator_result(context, var_value.value(), var_done.value());
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(return_end);
        self.store_object_field_root(
            TNode::<HeapObject>::from_t_node_js_map_iterator(receiver),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashMap,
        );
        self.goto(return_value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(MAP_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorPrototypeNextAssemblerVtable {
    pub destroy: unsafe fn(*mut MapIteratorPrototypeNextAssembler),
    pub delete: unsafe fn(*mut MapIteratorPrototypeNextAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut MapIteratorPrototypeNextAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut MapIteratorPrototypeNextAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut MapIteratorPrototypeNextAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for MapIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapIteratorPrototypeNextAssembler) {
        MapIteratorPrototypeNextAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static MAP_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapIteratorPrototypeNextAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MapIteratorPrototypeNextAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeHas(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetPrototypeHasAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeHas".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2393,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeHas);
        assembler.generate_set_prototype_has_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeHasAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeHasAssembler {
    pub unsafe fn generate_set_prototype_has_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1410_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1912_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2053_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"Set.prototype.has".p());
        let table = cast!(
            self,
            self.load_object_field(cast!(self, receiver, Object, HeapObject), offset_of!(JSMap, base.table) as i32),
            Object,
            OrderedHashSet
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.table_has_key_ordered_hash_set(TNode::from_t_node_context(context), table, key)),
            if_found,
            if_not_found,
            BranchHint::None,
        );
        self.bind(if_found);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_not_found);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeHasAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeHasAssembler),
    pub delete: unsafe fn(*mut SetPrototypeHasAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeHasAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeHasAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeHasAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeHasAssembler) { SetPrototypeHasAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeHasAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Checks if the set/map contains a key.
    pub unsafe fn table_has_key_ordered_hash_set(
        &self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        key: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let index = cast!(
            self,
            self.call_builtin_with_2_args::<Object, OrderedHashSet, JSAny>(
                builtin::FindOrderedHashSetEntry,
                context,
                table,
                key
            ),
            Object,
            Smi
        );
        self.smi_greater_than_or_equal(index, self.smi_constant_i32(0))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.entries
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeEntries(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        rt::object!(assembler = SetPrototypeEntriesAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeEntries".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2423,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeEntries);
        assembler.generate_set_prototype_entries_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeEntriesAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeEntriesAssembler {
    pub unsafe fn generate_set_prototype_entries_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_132_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"Set.prototype.entries".p());
        self.return_(TNode::from_t_node_heap_object(self.allocate_js_collection_iterator_js_set_iterator(
            context,
            ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
            cast!(self, receiver, Object, HeapObject),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-set.prototype.entries
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeEntriesAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeEntriesAssembler),
    pub delete: unsafe fn(*mut SetPrototypeEntriesAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeEntriesAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeEntriesAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeEntriesAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeEntriesAssembler) { SetPrototypeEntriesAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeEntriesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeEntriesAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-get-set.prototype.size
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeGetSize(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        rt::object!(assembler = SetPrototypeGetSizeAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeGetSize".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2433,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeGetSize);
        assembler.generate_set_prototype_get_size_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeGetSizeAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeGetSizeAssembler {
    pub unsafe fn generate_set_prototype_get_size_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_548_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_372_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"get Set.prototype.size".p());
        let table = self.load_object_field_as::<OrderedHashSet, MachineTypeOf_2<OrderedHashSet>>(
            cast!(self, receiver, Object, HeapObject),
            offset_of!(JSSet, base.table) as i32,
        );
        self.return_(self.load_object_field(
            TNode::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeGetSizeAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeGetSizeAssembler),
    pub delete: unsafe fn(*mut SetPrototypeGetSizeAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeGetSizeAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeGetSizeAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeGetSizeAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeGetSizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeGetSizeAssembler) { SetPrototypeGetSizeAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeGetSizeAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeGetSizeAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.foreach
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeForEach(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        rt::object!(assembler = SetPrototypeForEachAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeForEach".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2444,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeForEach);
        assembler.generate_set_prototype_for_each_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeForEachAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeForEachAssembler {
    pub unsafe fn generate_set_prototype_for_each_impl(&self) {
        let method_name = c"Set.prototype.forEach".p();
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::JSActualArgumentsCount);
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_846_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.base.p(), argc));
        let receiver = args.get_receiver();
        let callback = args.get_optional_argument_value_i32(0);
        let this_arg = args.get_optional_argument_value_i32(1);
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(receiver),
            instance_types::JS_SET_TYPE,
            method_name,
        );
        // Ensure that {callback} is actually callable.
        rt::object!(
            callback_not_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(callback))),
            callback_not_callable,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_callable(cast!(self, callback, JSAny, HeapObject))),
            callback_not_callable,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashSet>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashSet>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            >(
                cast!(
                    self,
                    self.load_object_field(
                        cast!(self, receiver, JSAny, HeapObject),
                        offset_of!(JSSet, base.table) as i32
                    ),
                    Object,
                    OrderedHashSet
                ),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_index.cast(), var_table.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = var_index.value();
        let mut table = var_table.value();
        {
            let table_2 = table;
            let index_2 = index;
            rt::scoped!(function_39, t = rt::function!(|_: *mut TNode<OrderedHashSet>, _: *mut TNode<IntPtrT>| {}));
            let mut t_2 = self.transition::<OrderedHashSet, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 }, 1, { OrderedHashSet::PREFIX_SIZE }>(table_2, index_2, t.p());
            Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t_2.p());
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t = self.next_skip_hash_table_holes::<OrderedHashSet, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }>(table, index, done_loop);
        Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), index.p())).assign_js_any(t.p());
        // Invoke the {callback} passing the {entry_key} (twice) and the {receiver}.
        self.call_js_any_with_3_args::<JSAny, JSAny, JSAny, JSAny>(
            context, callback, this_arg, entry_key, entry_key, receiver,
        );
        // Continue with the next entry.
        var_index.assign(index);
        var_table.assign(table);
        self.goto(loop_);
        self.bind(done_loop);
        args.pop_and_return(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(callback_not_callable);
        self.call_runtime_with_arg_2::<Object, JSAny>(
            FunctionId::ThrowCalledNonCallable,
            TNode::from_t_node_context(context),
            callback,
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeForEachAssembler),
    pub delete: unsafe fn(*mut SetPrototypeForEachAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeForEachAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeForEachAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeForEachAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeForEachAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeForEachAssembler) { SetPrototypeForEachAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeForEachAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeForEachAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.values
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeValues(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-set.prototype.values
        rt::object!(assembler = SetPrototypeValuesAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetPrototypeValues".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2500,
        );
        assembler.emit_builtin_prolog(builtin::SetPrototypeValues);
        assembler.generate_set_prototype_values_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetPrototypeValuesAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetPrototypeValuesAssembler {
    pub unsafe fn generate_set_prototype_values_impl(&self) {
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_57_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_344_VALUE.p() }),
        );
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_SET_TYPE, c"Set.prototype.values".p());
        self.return_(TNode::from_t_node_heap_object(self.allocate_js_collection_iterator_js_set_iterator(
            context,
            ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32,
            cast!(self, receiver, Object, HeapObject),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_PROTOTYPE_VALUES_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-set.prototype.values
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeValuesAssemblerVtable {
    pub destroy: unsafe fn(*mut SetPrototypeValuesAssembler),
    pub delete: unsafe fn(*mut SetPrototypeValuesAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetPrototypeValuesAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut SetPrototypeValuesAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetPrototypeValuesAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeValuesAssembler) { SetPrototypeValuesAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_VALUES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeValuesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SetPrototypeValuesAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
    #[cfg(feature = "builtins")]
    pub unsafe fn SetIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        rt::object!(assembler = SetIteratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetIteratorPrototypeNext".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2510,
        );
        assembler.emit_builtin_prolog(builtin::SetIteratorPrototypeNext);
        assembler.generate_set_iterator_prototype_next_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(SetIteratorPrototypeNextAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl SetIteratorPrototypeNextAssembler {
    pub unsafe fn generate_set_iterator_prototype_next_impl(&self) {
        let method_name = c"Set Iterator.prototype.next".p();
        let maybe_receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1066_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_462_VALUE.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSSetIterator.
        rt::object!(
            if_receiver_valid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_receiver_invalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_receiver))),
            if_receiver_invalid,
            GotoHint::None,
        );
        let receiver_instance_type = self.load_instance_type(cast!(self, maybe_receiver, Object, HeapObject));
        self.goto_if(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            BranchHint::None,
        );
        self.bind(if_receiver_invalid);
        self.throw_type_error_object(
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional_3::from_value_3::<_, String>(self.string_constant(method_name)),
            optional_3::from_value_2(maybe_receiver),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(if_receiver_valid);
        let receiver = cast!(self, maybe_receiver, Object, JSSetIterator);
        // Check if the {receiver} is exhausted.
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(self.true_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            return_value = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_done.cast(), var_value.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_entry =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = self.transition_and_update_js_set_iterator(receiver);
        Ptr::to(&mut tie_with_2_args(table.p(), index.p())).assign_pair(t.p());
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_2 = self.next_skip_hash_table_holes::<OrderedHashSet, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }>(table, index, return_end);
            Ptr::to(&mut tie_with_3_args(entry_key.p(), entry_start_position.p(), index.p())).assign_js_any(t_2.p());
        }
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::<HeapObject>::from_t_node_js_set_iterator(receiver),
            offset_of!(JSCollectionIterator, index) as i32,
            self.smi_tag(index),
        );
        var_value.assign(entry_key);
        var_done.assign(TNode::<Boolean>::from_t_node_false_read_only(self.false_constant()));
        // Check how to return the {key} (depending on {receiver} type).
        self.branch_integral_t(
            TNode::from_t_node(self.instance_type_equal(
                TNode::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            BranchHint::None,
        );
        self.bind(return_entry);
        let result = self.allocate_js_iterator_result_for_entry(context, var_value.value(), var_value.value());
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(return_value);
        let result = self.allocate_js_iterator_result(context, var_value.value(), var_done.value());
        self.return_(TNode::from_t_node_js_object(result));
        self.bind(return_end);
        self.store_object_field_root(
            TNode::<HeapObject>::from_t_node_js_set_iterator(receiver),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashSet,
        );
        self.goto(return_value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(SET_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE));
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIteratorPrototypeNextAssemblerVtable {
    pub destroy: unsafe fn(*mut SetIteratorPrototypeNextAssembler),
    pub delete: unsafe fn(*mut SetIteratorPrototypeNextAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut SetIteratorPrototypeNextAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut SetIteratorPrototypeNextAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut SetIteratorPrototypeNextAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for SetIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIteratorPrototypeNextAssembler) {
        SetIteratorPrototypeNextAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static SET_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<SetIteratorPrototypeNextAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SetIteratorPrototypeNextAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

pub trait TryLookupOrderedHashTableIndexValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn FindOrderedHashMapEntry(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FindOrderedHashMapEntryAssembler::construct(state));
        state.set_initial_debug_information(
            c"FindOrderedHashMapEntry".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2697,
        );
        assembler.emit_builtin_prolog(builtin::FindOrderedHashMapEntry);
        assembler.generate_find_ordered_hash_map_entry_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashMapEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(FindOrderedHashMapEntryAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl FindOrderedHashMapEntryAssembler {
    pub unsafe fn generate_find_ordered_hash_map_entry_impl(&self) {
        let table = self.parameter::<OrderedHashMap>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_51::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_71_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_51::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1932_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            entry_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.try_lookup_ordered_hash_table_index::<OrderedHashMap, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(table, key, entry_start_position, entry_found, not_found, TableLookupMode::Find);
        self.bind(entry_found);
        self.return_(TNode::from_t_node_smi(self.smi_tag(entry_start_position.value())));
        self.bind(not_found);
        self.return_(TNode::from_t_node_smi(self.smi_constant_i32(-1)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(FIND_ORDERED_HASH_MAP_ENTRY_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_51,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashMapEntryAssemblerVtable {
    pub destroy: unsafe fn(*mut FindOrderedHashMapEntryAssembler),
    pub delete: unsafe fn(*mut FindOrderedHashMapEntryAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut FindOrderedHashMapEntryAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut FindOrderedHashMapEntryAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut FindOrderedHashMapEntryAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for FindOrderedHashMapEntryAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindOrderedHashMapEntryAssembler) { FindOrderedHashMapEntryAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static FIND_ORDERED_HASH_MAP_ENTRY_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<FindOrderedHashMapEntryAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FindOrderedHashMapEntryAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn FindOrderedHashSetEntry(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FindOrderedHashSetEntryAssembler::construct(state));
        state.set_initial_debug_information(
            c"FindOrderedHashSetEntry".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            2715,
        );
        assembler.emit_builtin_prolog(builtin::FindOrderedHashSetEntry);
        assembler.generate_find_ordered_hash_set_entry_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashSetEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(FindOrderedHashSetEntryAssembler, base: CollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl FindOrderedHashSetEntryAssembler {
    pub unsafe fn generate_find_ordered_hash_set_entry_impl(&self) {
        let table = self.parameter::<OrderedHashSet>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_52::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_699_VALUE.p() }),
        );
        let original_key = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_52::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1663_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            entry_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.try_lookup_ordered_hash_table_index::<OrderedHashSet, 1, { OrderedHashSet::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }>(table, key, entry_start_position, entry_found, not_found, TableLookupMode::Find);
        self.bind(entry_found);
        self.return_(TNode::from_t_node_smi(self.smi_tag(entry_start_position.value())));
        self.bind(not_found);
        self.return_(TNode::from_t_node_smi(self.smi_constant_i32(-1)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(FIND_ORDERED_HASH_SET_ENTRY_ASSEMBLER_VTABLE));
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_52,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashSetEntryAssemblerVtable {
    pub destroy: unsafe fn(*mut FindOrderedHashSetEntryAssembler),
    pub delete: unsafe fn(*mut FindOrderedHashSetEntryAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut FindOrderedHashSetEntryAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut FindOrderedHashSetEntryAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut FindOrderedHashSetEntryAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for FindOrderedHashSetEntryAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindOrderedHashSetEntryAssembler) { FindOrderedHashSetEntryAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static FIND_ORDERED_HASH_SET_ENTRY_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<FindOrderedHashSetEntryAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FindOrderedHashSetEntryAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Adds {value} to a FixedArray keyed by {key} in {groups}.
    ///
    /// Utility used by Object.groupBy and Map.groupBy.
    pub unsafe fn add_value_to_keyed_group(
        &self,
        context: TNode<Context>,
        groups: TNode<OrderedHashMap>,
        original_key: TNode<JSAny>,
        value: TNode<Object>,
        method_name: TNode<String>,
    ) -> TNode<OrderedHashMap> {
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            key = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, self.base_code_assembler.p())
        );
        rt::scoped!(
            function_3<TNode<OrderedHashMap>>,
            grow = rt::function!({
                let context = context.p();
                let groups = groups.p();
                move || -> TNode<OrderedHashMap> {
                    let new_groups = cast!(
                        self,
                        self.call_runtime_with_2_args_2::<Object, OrderedHashMap, String>(
                            FunctionId::OrderedHashMapGrow,
                            TNode::from_t_node_context(*context),
                            *groups,
                            method_name
                        ),
                        Object,
                        OrderedHashMap
                    );
                    // The groups OrderedHashMap is not escaped to user script while grouping
                    // items, so there can't be live iterators. So we don't need to keep the
                    // pointer from the old table to the new one.
                    rt::object!(
                        did_grow = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        done = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    self.branch_integral_t(
                        TNode::from_t_node(self.tagged_equal(
                            TNode::from_t_node_ordered_hash_map(*groups),
                            TNode::from_t_node_ordered_hash_map(new_groups),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_262_VALUE.p() }),
                        )),
                        done,
                        did_grow,
                        BranchHint::None,
                    );
                    self.bind(did_grow);
                    self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(TNode::from_t_node_ordered_hash_map(*groups), OrderedHashTable::<OrderedHashMap, 2>::next_table_offset::<{ OrderedHashMap::PREFIX_SIZE }>(), self.smi_constant_i32(0));
                    self.goto(done);
                    self.bind(done);
                    new_groups
                }
            })
        );
        rt::scoped!(
            function_38,
            store_at_new_entry =
                rt::function!(move |table: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let table = *table;
                    let entry_start = *entry_start;
                    let array = self.allocate_array_list(self.uint32_constant(1));
                    self.array_list_set(array, self.uint32_constant(0), value);
                    self.array_list_set_length(array, self.uint32_constant(1));
                    self.store_key_value_in_ordered_hash_map_entry(
                        table,
                        TNode::from_t_node_js_any(key.value()),
                        TNode::from_t_node_array_list(array),
                        entry_start,
                        CheckBounds::Always,
                    );
                })
        );
        rt::scoped!(
            function_38,
            store_at_existing_entry =
                rt::function!(move |table: *mut TNode<OrderedHashMap>, entry_start: *mut TNode<IntPtrT>| {
                    let table = *table;
                    let entry_start = *entry_start;
                    let array = cast!(
                        self,
                        self.load_value_from_ordered_hash_map_entry(table, entry_start, CheckBounds::Always),
                        UnionStringArrayList,
                        ArrayList
                    );
                    let new_array = self.array_list_add(array, value);
                    self.store_key_value_in_ordered_hash_map_entry(
                        table,
                        TNode::from_t_node_js_any(key.value()),
                        TNode::from_t_node_array_list(new_array),
                        entry_start,
                        CheckBounds::Always,
                    );
                })
        );
        self.add_to_ordered_hash_table::<_, { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 }, 2, { OrderedHashMap::PREFIX_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(groups, key, grow.p(), store_at_new_entry.p(), store_at_existing_entry.p())
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn add_entry(
        &self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        key: TNode<Object>,
        value: TNode<Object>,
        number_of_elements: TNode<Int32T>,
    ) {
        // See EphemeronHashTable::AddEntry().
        let value_index = self.value_index_from_key_index(key_index);
        self.unsafe_store_fixed_array_element_int_ptr_t_object(
            TNode::from_t_node_ephemeron_hash_table(table),
            key_index,
            key,
            WriteBarrierMode::UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
            0,
        );
        self.unsafe_store_fixed_array_element_int_ptr_t_object(
            TNode::from_t_node_ephemeron_hash_table(table),
            value_index,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
        // See HashTableBase::element_added().
        self.unsafe_store_fixed_array_element(
            TNode::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            self.smi_from_int32(number_of_elements),
        );
    }

    pub unsafe fn get_hash(&self, key: TNode<HeapObject>, if_no_hash: Ptr<CodeAssemblerLabel>) -> TNode<IntPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_symbol =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(self.is_js_receiver(key)), if_symbol, GotoHint::None);
        var_hash.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_uint32_t(
                self.load_js_receiver_identity_hash(cast!(self, key, HeapObject, JSReceiver), if_no_hash),
            ),
        ))));
        self.goto(return_result);
        self.bind(if_symbol);
        var_hash.assign(self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_uint32_t(self.load_name_hash_assume_computed(cast!(self, key, HeapObject, Name))),
        ))));
        self.goto(return_result);
        self.bind(return_result);
        var_hash.value()
    }

    pub unsafe fn allocate_table(
        &self,
        variant: BaseCollectionsAssemblerVariant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        // See HashTable::New().
        rt::dcheck!(matches!(
            variant,
            BaseCollectionsAssemblerVariant::WeakSet | BaseCollectionsAssemblerVariant::WeakMap
        ));
        let capacity = self.hash_table_compute_capacity(at_least_space_for);
        // See HashTable::NewInternal().
        let length = self.key_index_from_entry(capacity);
        let table = cast!(
            self,
            self.allocate_fixed_array_int_ptr_t(
                ElementsKind::HOLEY_ELEMENTS,
                length,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        let map =
            self.heap_constant_no_hole::<Map, Handle_2<Map>>(EphemeronHashTable::get_map(self.isolate().roots_table()));
        self.store_map_no_write_barrier_map(TNode::from_t_node_fixed_array(table), map);
        self.store_fixed_array_element_object(
            table,
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::from_t_node_smi(self.smi_constant_i32(0)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        self.store_fixed_array_element_object(
            table,
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::from_t_node_smi(self.smi_constant_i32(0)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        self.store_fixed_array_element_object(
            table,
            HashTableBase::CAPACITY_INDEX,
            TNode::from_t_node_smi(self.smi_from_int_ptr(capacity)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        let start = self.key_index_from_entry(self.int_ptr_constant(0));
        self.fill_fixed_array_with_value(ElementsKind::HOLEY_ELEMENTS, table, start, length, RootIndex::UndefinedValue);
        TNode::from_t_node_fixed_array(table)
    }

    /// Generates and sets the identity for a JSRececiver.
    pub unsafe fn create_identity_hash(&self, key: TNode<Object>) -> TNode<Smi> {
        let function_addr = self.external_constant(ExternalReference::jsreceiver_create_identity_hash());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        cast!(self, self.call_c_function_with_2_cargs::<ExternalReference, Object>(function_addr.to_node_ptr(), optional_3::from_value_2(type_tagged), make_pair::<Ptr<MachineType>, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr), make_pair::<Ptr<MachineType>, Ptr<TNode<Object>>, _, _, MachineType, TNode<Object>>(type_tagged, key)), Smi)
    }

    pub unsafe fn entry_mask(&self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.int_ptr_sub(capacity, self.int_ptr_constant(1))
    }

    pub unsafe fn coefficient(&self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        const { assert!(EphemeronHashTableShape::DO_HASH_SPREADING) };
        rt::dcheck!(*HASH_BITS.p() >= 1);
        rt::dcheck!(*HASH_BITS.p() <= 32);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            coeff = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(1), self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                coeff.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(capacity),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1i32.wrapping_shl(*HASH_BITS.p()) as isize)),
            )),
            done,
            GotoHint::None,
        );
        coeff.assign(self.signed_word_t(self.word_shr_word_t(
            TNode::from_t_node_int_ptr_t(capacity),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(*HASH_BITS.p() as isize)),
        )));
        self.goto(done);
        self.bind(done);
        coeff.value()
    }

    pub unsafe fn find_key_index(
        &self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        key_compare: Ptr<function_5<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>>,
    ) -> TNode<IntPtrT> {
        // See HashTable::FirstProbe().
        let entry_mask = self.entry_mask(capacity);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.word_and(self.int_ptr_mul(key_hash, self.coefficient(capacity)), entry_mask),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_count = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_count.cast(), var_entry.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        let key_index = self.key_index_from_entry(var_entry.value());
        let entry_key = self.unsafe_load_fixed_array_element(cast!(self, table, HeapObject, FixedArray), key_index, 0);
        key_compare.call_4(entry_key, if_found);
        // See HashTable::next_probe().
        self.increment::<IntPtrT>(var_count, 1);
        var_entry.assign(self.word_and(self.int_ptr_add(var_entry.value(), var_count.value()), entry_mask));
        self.goto(loop_);
        self.bind(if_found);
        key_index
    }

    /// Builds code that finds an EphemeronHashTable entry available for a new
    /// entry.
    pub unsafe fn find_key_index_for_insertion(
        &self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        // See HashTable::find_insertion_entry().
        let is_not_live = FindKeyIndexForInsertionClosure { this_: self.p() };
        rt::object!(
            function_5<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = function_5::<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>::construct::<
                FindKeyIndexForInsertionClosure,
            >(is_not_live)
        );
        self.find_key_index(table, key_hash, capacity, t)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindKeyIndexForInsertionClosure {
    /// This is the negative form of BaseShape::is_live().
    pub this_: Ptr<WeakCollectionsBuiltinsAssembler>,
}

#[cfg(feature = "builtins")]
impl FindKeyIndexForInsertionClosure {
    #[inline]
    pub unsafe fn call(&self, entry_key: TNode<Object>, if_found: Ptr<CodeAssemblerLabel>) {
        // This is the negative form of BaseShape::is_live().
        self.this_.goto_if(
            TNode::from_t_node(self.this_.word32_or_bool_t(
                self.this_.is_the_hole(
                    entry_key,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2055_VALUE.p() }),
                ),
                self.this_.is_undefined(
                    entry_key,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_320_VALUE.p() }),
                ),
            )),
            if_found,
            GotoHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    /// Builds code that finds the EphemeronHashTable entry with key that matches
    /// {key} and returns the entry's key index. If {key} cannot be found, jumps to
    /// {if_not_found}.
    pub unsafe fn find_key_index_for_key(
        &self,
        table: TNode<HeapObject>,
        mut key: TNode<Object>,
        hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        mut if_not_found: Ptr<CodeAssemblerLabel>,
    ) -> TNode<IntPtrT> {
        // See HashTable::FindEntry().
        let match_key_or_exit_on_empty =
            FindKeyIndexForKeyClosure { this_: self.p(), if_not_found: if_not_found.p(), key: key.p() };
        rt::object!(
            function_5<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>,
            t = function_5::<*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel>::construct::<
                FindKeyIndexForKeyClosure,
            >(match_key_or_exit_on_empty)
        );
        self.find_key_index(table, hash, capacity, t)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindKeyIndexForKeyClosure {
    pub this_: Ptr<WeakCollectionsBuiltinsAssembler>,
    pub if_not_found: Ptr<Ptr<CodeAssemblerLabel>>,
    pub key: Ptr<TNode<Object>>,
}

#[cfg(feature = "builtins")]
impl FindKeyIndexForKeyClosure {
    #[inline]
    pub unsafe fn call(&self, entry_key: TNode<Object>, if_same: Ptr<CodeAssemblerLabel>) {
        self.this_.goto_if(
            TNode::from_t_node(self.this_.is_undefined(
                entry_key,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_41_VALUE.p() }),
            )),
            *self.if_not_found,
            GotoHint::None,
        );
        self.this_.goto_if(
            TNode::from_t_node(self.this_.tagged_equal(
                TNode::from_t_node_object(entry_key),
                TNode::from_t_node_object(*self.key),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1006_VALUE.p() }),
            )),
            if_same,
            GotoHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn key_index_from_entry(&self, entry: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // See HashTable::KeyAt().
        // (entry * ENTRY_SIZE) + ELEMENTS_START_INDEX + ENTRY_KEY_INDEX
        self.int_ptr_add(
            self.int_ptr_mul(entry, self.int_ptr_constant(ENTRY_SIZE as isize)),
            self.int_ptr_constant((ELEMENTS_START_INDEX + ENTRY_KEY_INDEX) as isize),
        )
    }

    pub unsafe fn load_number_of_elements(&self, table: TNode<EphemeronHashTable>, offset: i32) -> TNode<Int32T> {
        let number_of_elements = self.smi_to_int32(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                TNode::from_t_node_ephemeron_hash_table(table),
                HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
                0
            ),
            Object,
            Smi
        ));
        self.int32_add(number_of_elements, self.int32_constant(offset))
    }

    pub unsafe fn load_number_of_deleted(&self, table: TNode<EphemeronHashTable>, offset: i32) -> TNode<Int32T> {
        let number_of_deleted = self.smi_to_int32(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                TNode::from_t_node_ephemeron_hash_table(table),
                HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
                0
            ),
            Object,
            Smi
        ));
        self.int32_add(number_of_deleted, self.int32_constant(offset))
    }

    pub unsafe fn load_table(&self, collection: TNode<JSWeakCollection>) -> TNode<EphemeronHashTable> {
        cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_weak_collection(collection),
                offset_of!(JSWeakCollection, table) as i32
            ),
            Object,
            EphemeronHashTable
        )
    }

    pub unsafe fn load_table_capacity(&self, table: TNode<EphemeronHashTable>) -> TNode<IntPtrT> {
        self.positive_smi_untag(cast!(
            self,
            self.unsafe_load_fixed_array_element_i32(
                TNode::from_t_node_ephemeron_hash_table(table),
                HashTableBase::CAPACITY_INDEX,
                0
            ),
            Object,
            Smi
        ))
    }

    pub unsafe fn insufficient_capacity_to_add(
        &self,
        capacity: TNode<Int32T>,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<Word32T> {
        // This is the negative form of HashTable::has_sufficient_capacity_to_add().
        // Return true if:
        //   - more than 50% of the available space are deleted elements
        //   - less than 50% will be available
        let available = self.int32_sub(capacity, number_of_elements);
        let half_available = self.signed(self.word32_shr_word32_t_i32(TNode::from_t_node_int32_t(available), 1));
        let needed_available =
            self.signed(self.word32_shr_word32_t_i32(TNode::from_t_node_int32_t(number_of_elements), 1));
        // deleted > half
        // elements + needed available > capacity
        TNode::from_t_node(self.word32_or_bool_t(
            self.int32_greater_than(
                TNode::from_t_node_int32_t(number_of_deleted),
                TNode::from_t_node_int32_t(half_available),
            ),
            self.int32_greater_than(
                TNode::from_t_node_int32_t(self.int32_add(number_of_elements, needed_available)),
                TNode::from_t_node_int32_t(capacity),
            ),
        ))
    }

    pub unsafe fn remove_entry(
        &self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        number_of_elements: TNode<IntPtrT>,
    ) {
        // See EphemeronHashTable::remove_entry().
        let value_index = self.value_index_from_key_index(key_index);
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ephemeron_hash_table(table),
            key_index,
            TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ephemeron_hash_table(table),
            value_index,
            TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        // See HashTableBase::element_removed().
        let number_of_deleted = self.load_number_of_deleted(table, 1);
        self.store_fixed_array_element_object(
            TNode::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::from_t_node_smi(self.smi_from_int_ptr(number_of_elements)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        self.store_fixed_array_element_object(
            TNode::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::from_t_node_smi(self.smi_from_int32(number_of_deleted)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    pub unsafe fn should_rehash(
        &self,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<BoolT> {
        // Rehash if more than 33% of the entries are deleted.
        self.int32_greater_than_or_equal(
            TNode::from_t_node_int32_t(self.word32_shl_i32(number_of_deleted, 1)),
            TNode::from_t_node_int32_t(number_of_elements),
        )
    }

    pub unsafe fn should_shrink(&self, capacity: TNode<IntPtrT>, number_of_elements: TNode<IntPtrT>) -> TNode<Word32T> {
        // See HashTable::Shrink().
        let quarter_capacity = self.word_shr_int_ptr_t(capacity, 2);
        // Shrink to fit the number of elements if only a quarter of the
        // capacity is filled with elements.
        // Allocate a new dictionary with room for at least the current
        // number of elements. The allocation method will make sure that
        // there is extra room in the dictionary for additions. Don't go
        // lower than room for 16 elements.
        TNode::from_t_node(self.word32_and_bool_t(
            self.int_ptr_less_than_or_equal(
                TNode::from_t_node_int_ptr_t(number_of_elements),
                TNode::from_t_node_int_ptr_t(quarter_capacity),
            ),
            self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(number_of_elements),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(16)),
            ),
        ))
    }

    pub unsafe fn value_index_from_key_index(&self, key_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.int_ptr_add(
            key_index,
            self.int_ptr_constant((ObjectHashTableShapeBase::ENTRY_VALUE_INDEX - ENTRY_KEY_INDEX) as isize),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapConstructor".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3037,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapConstructor);
        assembler.generate_weak_map_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapConstructorAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapConstructorAssembler {
    pub unsafe fn generate_weak_map_constructor_impl(&self) {
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1073_VALUE.p() }),
        );
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::JSActualArgumentsCount,
            )));
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1184_VALUE.p() }),
        );
        self.generate_constructor(
            BaseCollectionsAssemblerVariant::WeakMap,
            Handle_2::from_handle(self.isolate().factory().weak_map_string()),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_CONSTRUCTOR_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapConstructorAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapConstructorAssembler),
    pub delete: unsafe fn(*mut WeakMapConstructorAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapConstructorAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakMapConstructorAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapConstructorAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapConstructorAssembler) { WeakMapConstructorAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakMapConstructorAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakSetConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakSetConstructor".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3047,
        );
        assembler.emit_builtin_prolog(builtin::WeakSetConstructor);
        assembler.generate_weak_set_constructor_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakSetConstructorAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakSetConstructorAssembler {
    pub unsafe fn generate_weak_set_constructor_impl(&self) {
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_119_VALUE.p() }),
        );
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::JSActualArgumentsCount,
            )));
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1570_VALUE.p() }),
        );
        self.generate_constructor(
            BaseCollectionsAssemblerVariant::WeakSet,
            Handle_2::from_handle(self.isolate().factory().weak_set_string()),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_SET_CONSTRUCTOR_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetConstructorAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakSetConstructorAssembler),
    pub delete: unsafe fn(*mut WeakSetConstructorAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakSetConstructorAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakSetConstructorAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakSetConstructorAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakSetConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetConstructorAssembler) { WeakSetConstructorAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakSetConstructorAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapLookupHashIndex(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapLookupHashIndexAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapLookupHashIndex".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3057,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapLookupHashIndex);
        assembler.generate_weak_map_lookup_hash_index_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapLookupHashIndexAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapLookupHashIndexAssembler {
    pub unsafe fn generate_weak_map_lookup_hash_index_impl(&self) {
        let table = self.parameter::<EphemeronHashTable>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_55::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1915_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_55::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_952_VALUE.p() }),
        );
        rt::object!(
            if_cannot_be_held_weakly =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(key, if_cannot_be_held_weakly);
        let hash = self.get_hash(cast!(self, key, Object, HeapObject), if_cannot_be_held_weakly);
        let capacity = self.load_table_capacity(table);
        let key_index = self.find_key_index_for_key(
            TNode::from_t_node_ephemeron_hash_table(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        self.return_(TNode::from_t_node_smi(self.smi_tag(self.value_index_from_key_index(key_index))));
        self.bind(if_cannot_be_held_weakly);
        self.return_(TNode::from_t_node_smi(self.smi_constant_i32(-1)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_55,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_LOOKUP_HASH_INDEX_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapLookupHashIndexAssembler),
    pub delete: unsafe fn(*mut WeakMapLookupHashIndexAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapLookupHashIndexAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut WeakMapLookupHashIndexAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapLookupHashIndexAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapLookupHashIndexAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapLookupHashIndexAssembler) { WeakMapLookupHashIndexAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_LOOKUP_HASH_INDEX_ASSEMBLER_VTABLE: rt::Const<
    (rt::VTable<WeakMapLookupHashIndexAssemblerVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakMapLookupHashIndexAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn table_get_if_exists(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSWeakMap>,
        table: TNode<EphemeronHashTable>,
        key: TNode<JSAny>,
        if_found: Ptr<CodeAssemblerLabel>,
        if_not_found: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSAny> {
        let index = cast!(
            self,
            self.call_builtin_with_2_args::<Object, EphemeronHashTable, JSAny>(
                builtin::WeakMapLookupHashIndex,
                TNode::from_t_node_context(context),
                table,
                key
            ),
            Object,
            Smi
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_smi(index),
                TNode::from_t_node_smi(self.smi_constant_i32(-1)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_424_VALUE.p() }),
            )),
            if_not_found,
            GotoHint::None,
        );
        let res = cast!(
            self,
            self.load_fixed_array_element_t_node::<IntPtrT>(
                TNode::from_t_node_ephemeron_hash_table(table),
                self.smi_untag(index),
                0,
                CheckBounds::Always
            ),
            Object,
            JSAny
        );
        self.goto(if_found);
        res
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGet(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeGetAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeGet".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3090,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeGet);
        assembler.generate_weak_map_prototype_get_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeGetAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetAssembler {
    pub unsafe fn generate_weak_map_prototype_get_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_845_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1248_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_271_VALUE.p() }),
        );
        rt::object!(
            return_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.get".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSWeakMap);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let res = TNode::<Object>::from_t_node_js_any(self.table_get_if_exists(
            context,
            receiver,
            self.load_table(TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver)),
            key,
            if_found,
            if_not_found,
        ));
        self.bind(if_found);
        self.return_(res);
        self.bind(if_not_found);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapPrototypeGetAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakMapPrototypeGetAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapPrototypeGetAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeGetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetAssembler) { WeakMapPrototypeGetAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeGetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakMapPrototypeGetAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeHas(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeHasAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeHas".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3112,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeHas);
        assembler.generate_weak_map_prototype_has_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeHasAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeHasAssembler {
    pub unsafe fn generate_weak_map_prototype_has_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_474_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1372_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1599_VALUE.p() }),
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.has".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSWeakMap);
        let table = self.load_table(TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver));
        let index = self.call_builtin_with_2_args::<Object, EphemeronHashTable, JSAny>(
            builtin::WeakMapLookupHashIndex,
            TNode::from_t_node_context(context),
            table,
            key,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_smi(self.smi_constant_i32(-1)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1487_VALUE.p() }),
            )),
            return_false,
            GotoHint::None,
        );
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeHasAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeHasAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeHasAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapPrototypeHasAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakMapPrototypeHasAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapPrototypeHasAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeHasAssembler) { WeakMapPrototypeHasAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakMapPrototypeHasAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// Helper that removes the entry with a given key from the backing store
    /// (EphemeronHashTable) of a WeakMap or WeakSet.
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakCollectionDelete(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        rt::object!(assembler = WeakCollectionDeleteAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakCollectionDelete".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3137,
        );
        assembler.emit_builtin_prolog(builtin::WeakCollectionDelete);
        assembler.generate_weak_collection_delete_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionDeleteAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakCollectionDeleteAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakCollectionDeleteAssembler {
    pub unsafe fn generate_weak_collection_delete_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_50::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1985_VALUE.p() }),
        );
        let collection = self.parameter::<JSWeakCollection>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_50::Collection,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1200_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_50::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_364_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_cannot_be_held_weakly =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(key, if_cannot_be_held_weakly);
        let hash = self.get_hash(cast!(self, key, Object, HeapObject), if_cannot_be_held_weakly);
        let table = self.load_table(collection);
        let capacity = self.load_table_capacity(table);
        let key_index = self.find_key_index_for_key(
            TNode::from_t_node_ephemeron_hash_table(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        let number_of_elements = self.load_number_of_elements(table, -1);
        self.goto_if(
            TNode::<IntegralT>::from_t_node_word32_t(
                self.should_shrink(
                    capacity,
                    self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(number_of_elements)),
                ),
            ),
            call_runtime,
            GotoHint::None,
        );
        self.remove_entry(
            table,
            key_index,
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(number_of_elements)),
        );
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_cannot_be_held_weakly);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        self.bind(call_runtime);
        self.return_(self.call_runtime_object_object_object::<JSWeakCollection, Smi>(
            FunctionId::WeakCollectionDelete,
            TNode::from_t_node_context(context),
            collection,
            key,
            self.smi_tag(hash),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_50,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_COLLECTION_DELETE_ASSEMBLER_VTABLE));
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionDeleteAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakCollectionDeleteAssembler),
    pub delete: unsafe fn(*mut WeakCollectionDeleteAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakCollectionDeleteAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakCollectionDeleteAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakCollectionDeleteAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakCollectionDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionDeleteAssembler) { WeakCollectionDeleteAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTION_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakCollectionDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCollectionDeleteAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn add_to_ephemeron_hash_table(
        &self,
        context: TNode<Context>,
        collection: TNode<JSWeakCollection>,
        key: TNode<HeapObject>,
        value: TNode<JSAny>,
        existing_entry: Ptr<function_33>,
    ) {
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_no_hash =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let table = self.load_table(collection);
        let capacity = self.load_table_capacity(table);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.get_hash(key, if_no_hash), self.base_code_assembler.p())
        );
        let key_index = self.find_key_index_for_key(
            TNode::from_t_node_ephemeron_hash_table(table),
            TNode::from_t_node_heap_object(key),
            var_hash.value(),
            capacity,
            if_not_found,
        );
        existing_entry.call_2(table, self.value_index_from_key_index(key_index), value);
        self.goto(done);
        self.bind(if_no_hash);
        var_hash.assign(self.smi_untag(self.create_identity_hash(TNode::from_t_node_heap_object(key))));
        self.goto(if_not_found);
        self.bind(if_not_found);
        let number_of_deleted = self.load_number_of_deleted(table, 0);
        let number_of_elements = self.load_number_of_elements(table, 1);
        // TODO(pwong): Port HashTable's Rehash() and ensure_capacity() to CSA.
        self.goto_if(
            TNode::<IntegralT>::from_t_node_word32_t(self.word32_or_word32_t(
                TNode::from_t_node(self.should_rehash(number_of_elements, number_of_deleted)),
                self.insufficient_capacity_to_add(
                    self.truncate_int_ptr_to_int32(capacity),
                    number_of_elements,
                    number_of_deleted,
                ),
            )),
            call_runtime,
            GotoHint::None,
        );
        let insertion_key_index = self.find_key_index_for_insertion(
            TNode::from_t_node_ephemeron_hash_table(table),
            var_hash.value(),
            capacity,
        );
        self.add_entry(
            table,
            insertion_key_index,
            TNode::from_t_node_heap_object(key),
            TNode::from_t_node_js_any(value),
            number_of_elements,
        );
        self.goto(done);
        self.bind(call_runtime);
        self.call_runtime_with_4_args_2::<Object, JSWeakCollection, HeapObject, JSAny, Smi>(
            FunctionId::WeakCollectionSet,
            TNode::from_t_node_context(context),
            collection,
            key,
            value,
            self.smi_tag(var_hash.value()),
        );
        self.goto(done);
        self.bind(done);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    /// Helper that sets the key and value to the backing store (EphemeronHashTable)
    /// of a WeakMap or WeakSet.
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakCollectionSet(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        rt::object!(assembler = WeakCollectionSetAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakCollectionSet".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3221,
        );
        assembler.emit_builtin_prolog(builtin::WeakCollectionSet);
        assembler.generate_weak_collection_set_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakCollectionSetAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakCollectionSetAssembler {
    pub unsafe fn generate_weak_collection_set_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1828_VALUE.p() }),
        );
        let collection = self.parameter::<JSWeakCollection>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::Collection,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_639_VALUE.p() }),
        );
        let key = self.parameter::<HeapObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_999_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_692_VALUE.p() }),
        );
        let store_at_existing_entry = GenerateWeakCollectionSetImplClosure { this_: self.p() };
        {
            rt::object!(
                function_33,
                t = function_33::construct::<GenerateWeakCollectionSetImplClosure>(store_at_existing_entry)
            );
            self.add_to_ephemeron_hash_table(context, collection, key, value, t);
        }
        self.return_(TNode::from_t_node_js_weak_collection(collection));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakCollectionSetImplClosure {
    pub this_: Ptr<WeakCollectionSetAssembler>,
}

#[cfg(feature = "builtins")]
impl GenerateWeakCollectionSetImplClosure {
    #[inline]
    pub unsafe fn call(&self, table: TNode<EphemeronHashTable>, entry_start: TNode<IntPtrT>, value: TNode<JSAny>) {
        self.this_.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_ephemeron_hash_table(table),
            entry_start,
            TNode::from_t_node_js_any(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionSetAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_23,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_COLLECTION_SET_ASSEMBLER_VTABLE));
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakCollectionSetAssembler),
    pub delete: unsafe fn(*mut WeakCollectionSetAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakCollectionSetAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakCollectionSetAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakCollectionSetAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakCollectionSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionSetAssembler) { WeakCollectionSetAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTION_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakCollectionSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCollectionSetAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeDelete(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeDeleteAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeDelete".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3240,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeDelete);
        assembler.generate_weak_map_prototype_delete_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeDeleteAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeDeleteAssembler {
    pub unsafe fn generate_weak_map_prototype_delete_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_581_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_868_VALUE.p() }),
        );
        let mut key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.delete".p(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        self.check_2(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!({
                    let key = key.p();
                    move || {
                        self.tagged_not_equal(
                            TNode::from_t_node_object(*key),
                            TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1728_VALUE.p() }),
                        )
                    }
                }))
                .0,
            ),
            c"TaggedNotEqual(key, TheHoleConstant())".p(),
            initializer_list::new(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1017_VALUE.p() }),
        );
        self.return_(self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::WeakCollectionDelete,
            TNode::from_t_node_context(context),
            receiver,
            key,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeDeleteAssembler) { WeakMapPrototypeDeleteAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeSet(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeSetAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeSet".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3254,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeSet);
        assembler.generate_weak_map_prototype_set_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeSetAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeSetAssembler {
    pub unsafe fn generate_weak_map_prototype_set_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_866_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_763_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_762_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1352_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.set".p(),
        );
        rt::object!(
            throw_invalid_key =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(key, throw_invalid_key);
        self.return_(self.call_builtin_with_3_args::<Object, Object, Object, Object>(
            builtin::WeakCollectionSet,
            TNode::from_t_node_context(context),
            receiver,
            key,
            value,
        ));
        self.bind(throw_invalid_key);
        self.throw_type_error(context, MessageTemplate::InvalidWeakMapKey, Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeSetAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeSetAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeSetAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapPrototypeSetAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakMapPrototypeSetAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapPrototypeSetAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeSetAssembler) { WeakMapPrototypeSetAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakMapPrototypeSetAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeGetOrInsertAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeGetOrInsert".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3273,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeGetOrInsert);
        assembler.generate_weak_map_prototype_get_or_insert_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeGetOrInsertAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertAssembler {
    pub unsafe fn generate_weak_map_prototype_get_or_insert_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1367_VALUE.p() }),
        );
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1798_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1705_VALUE.p() }),
        );
        let orig_value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsert".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSWeakMap);
        rt::object!(
            throw_invalid_key =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(key, throw_invalid_key);
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            value = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(orig_value, self.base_code_assembler.p())
        );
        let existing_entry = GenerateWeakMapPrototypeGetOrInsertImplClosure { this_: self.p(), value };
        {
            rt::temp!(t, function_33);
            self.add_to_ephemeron_hash_table(
                context,
                TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver),
                cast!(self, key, Object, HeapObject),
                orig_value,
                {
                    t.p().construct(existing_entry);
                    t.live()
                },
            );
        }
        self.return_(TNode::from_t_node_js_any(value.value()));
        self.bind(throw_invalid_key);
        self.throw_type_error(context, MessageTemplate::InvalidWeakMapKey, Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakMapPrototypeGetOrInsertImplClosure {
    pub this_: Ptr<WeakMapPrototypeGetOrInsertAssembler>,
    pub value: Ptr<TypedCodeAssemblerVariable<JSAny>>,
}

#[cfg(feature = "builtins")]
impl GenerateWeakMapPrototypeGetOrInsertImplClosure {
    #[inline]
    pub unsafe fn call(&self, table: TNode<EphemeronHashTable>, entry_start: TNode<IntPtrT>, unused_: TNode<JSAny>) {
        self.value.assign(cast_2!(
            self,
            self.this_.load_fixed_array_element_t_node::<IntPtrT>(
                TNode::from_t_node_ephemeron_hash_table(table),
                entry_start,
                0,
                CheckBounds::Always
            ),
            Object,
            JSAny
        ));
    }
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeGetOrInsertAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetOrInsertAssembler) {
        WeakMapPrototypeGetOrInsertAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakMapPrototypeGetOrInsertAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakMapPrototypeGetOrInsertComputedAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakMapPrototypeGetOrInsertComputed".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3302,
        );
        assembler.emit_builtin_prolog(builtin::WeakMapPrototypeGetOrInsertComputed);
        assembler.generate_weak_map_prototype_get_or_insert_computed_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertComputedAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakMapPrototypeGetOrInsertComputedAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn generate_weak_map_prototype_get_or_insert_computed_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2003_VALUE.p() }),
        );
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1544_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_908_VALUE.p() }),
        );
        let callback = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Callbackfn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_977_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsertComputed".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSWeakMap);
        self.throw_if_not_callable(context, callback, c"WeakMap.prototype.getOrInsertComputed".p());
        rt::object!(
            throw_invalid_key =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(key, throw_invalid_key);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_found =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let res = self.table_get_if_exists(
            context,
            receiver,
            self.load_table(TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver)),
            cast!(self, key, Object, JSAny),
            if_found,
            if_not_found,
        );
        self.bind(if_found);
        self.return_(TNode::from_t_node_js_any(res));
        self.bind(if_not_found);
        let value = TNode::<Object>::from_t_node_js_any(self.call_js_any_with_arg::<Object, Object>(
            context,
            callback,
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            key,
        ));
        // NOTE: The WeakMap may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        self.call_builtin_with_3_args::<Object, JSWeakMap, Object, Object>(
            builtin::WeakCollectionSet,
            TNode::from_t_node_context(context),
            receiver,
            key,
            value,
        );
        self.return_(value);
        self.bind(throw_invalid_key);
        self.throw_type_error(context, MessageTemplate::InvalidWeakMapKey, Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertComputedAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertComputedAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection:
        unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeGetOrInsertComputedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetOrInsertComputedAssembler) {
        WeakMapPrototypeGetOrInsertComputedAssembler::destroy(&*this)
    }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertComputedAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WeakMapPrototypeGetOrInsertComputedAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                Ptr::new(p4),
                Ptr::new(p5),
                Ptr::new(p6),
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                BaseCollectionsAssemblerVariant::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeAdd(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakSetPrototypeAddAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakSetPrototypeAdd".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3336,
        );
        assembler.emit_builtin_prolog(builtin::WeakSetPrototypeAdd);
        assembler.generate_weak_set_prototype_add_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeAddAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakSetPrototypeAddAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakSetPrototypeAddAssembler {
    pub unsafe fn generate_weak_set_prototype_add_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1455_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1627_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_923_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.add".p(),
        );
        rt::object!(
            throw_invalid_value =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_cannot_be_held_weakly(value, throw_invalid_value);
        self.return_(self.call_builtin_with_3_args::<Object, Object, Object, ReadOnly<True>>(
            builtin::WeakCollectionSet,
            TNode::from_t_node_context(context),
            receiver,
            value,
            self.true_constant(),
        ));
        self.bind(throw_invalid_value);
        self.throw_type_error(context, MessageTemplate::InvalidWeakSetValue, Ptr::null(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeAddAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakSetPrototypeAddAssembler),
    pub delete: unsafe fn(*mut WeakSetPrototypeAddAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakSetPrototypeAddAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakSetPrototypeAddAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakSetPrototypeAddAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakSetPrototypeAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeAddAssembler) { WeakSetPrototypeAddAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeAddAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakSetPrototypeAddAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeDelete(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakSetPrototypeDeleteAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakSetPrototypeDelete".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3354,
        );
        assembler.emit_builtin_prolog(builtin::WeakSetPrototypeDelete);
        assembler.generate_weak_set_prototype_delete_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakSetPrototypeDeleteAssembler, base: CodeStubAssembler);

#[cfg(feature = "builtins")]
impl WeakSetPrototypeDeleteAssembler {
    pub unsafe fn generate_weak_set_prototype_delete_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1054_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_848_VALUE.p() }),
        );
        let mut value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1624_VALUE.p() }),
        );
        self.throw_if_not_instance_type(
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.delete".p(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        self.check_2(
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!({
                    let value = value.p();
                    move || {
                        self.tagged_not_equal(
                            TNode::from_t_node_object(*value),
                            TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_163_VALUE.p() }),
                        )
                    }
                }))
                .0,
            ),
            c"TaggedNotEqual(value, TheHoleConstant())".p(),
            initializer_list::new(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_204_VALUE.p() }),
        );
        self.return_(self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::WeakCollectionDelete,
            TNode::from_t_node_context(context),
            receiver,
            value,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakSetPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeDeleteAssembler) { WeakSetPrototypeDeleteAssembler::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeHas(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WeakSetPrototypeHasAssembler::construct(state));
        state.set_initial_debug_information(
            c"WeakSetPrototypeHas".p(),
            c"../../src/builtins/builtins-collections-gen.cc".p(),
            3368,
        );
        assembler.emit_builtin_prolog(builtin::WeakSetPrototypeHas);
        assembler.generate_weak_set_prototype_has_impl();
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
rt::derives!(WeakSetPrototypeHasAssembler, base: WeakCollectionsBuiltinsAssembler);

#[cfg(feature = "builtins")]
impl WeakSetPrototypeHasAssembler {
    pub unsafe fn generate_weak_set_prototype_has_impl(&self) {
        let orig_receiver = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1366_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_912_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.throw_if_not_instance_type(
            context,
            TNode::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.has".p(),
        );
        let receiver = cast!(self, orig_receiver, JSAny, JSWeakSet);
        let table = self.load_table(TNode::<JSWeakCollection>::from_t_node_js_weak_set(receiver));
        let index = self.call_builtin_with_2_args::<Object, EphemeronHashTable, JSAny>(
            builtin::WeakMapLookupHashIndex,
            TNode::from_t_node_context(context),
            table,
            key,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(index),
                TNode::from_t_node_smi(self.smi_constant_i32(-1)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_253_VALUE.p() }),
            )),
            return_false,
            GotoHint::None,
        );
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WeakCollectionsBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WeakCollectionsBuiltinsAssembler::construct(self, state);
        self.m().vptr = Ptr::new(rt::table!(WEAK_SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE));
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeHasAssemblerVtable {
    pub destroy: unsafe fn(*mut WeakSetPrototypeHasAssembler),
    pub delete: unsafe fn(*mut WeakSetPrototypeHasAssembler),
    pub get_entries_if_fast_collection_or_iterable: unsafe fn(
        *mut WeakSetPrototypeHasAssembler,
        u32,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub add_constructor_entries_from_fast_collection: unsafe fn(*mut WeakSetPrototypeHasAssembler, u32, usize, usize),
    pub allocate_table: unsafe fn(*mut WeakSetPrototypeHasAssembler, u32, usize) -> TNode<HeapObject>,
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakSetPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeHasAssembler) { WeakSetPrototypeHasAssembler::destroy(&*this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakSetPrototypeHasAssemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).get_entries_if_fast_collection_or_iterable(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    Ptr::new(p4),
                    Ptr::new(p5),
                    Ptr::new(p6),
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler).add_constructor_entries_from_fast_collection(
                    BaseCollectionsAssemblerVariant::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut WeakCollectionsBuiltinsAssembler)
                    .allocate_table(BaseCollectionsAssemblerVariant::from_raw(p1), rt::same_bytes(p2))
            },
        },
    },));
