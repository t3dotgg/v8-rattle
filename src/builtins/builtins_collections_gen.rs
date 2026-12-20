// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-collections-gen.cc, src/builtins/builtins-collections-gen.h

use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle::New;
use crate::lib::functional::{Construct_7, __policy_storage, function_2, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::tuple::{tie, tie_3};
use crate::lib::utility::make_pair;
use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::base::hashing::{RAPIDHASH_SECRET1, RAPIDHASH_SECRET2};
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::Generate;
use crate::src::common::globals::{BranchHint, GotoHint, IterationKind, SMI_HASH_MASK, TAGGED_SIZE};
use crate::src::handles::handles::Handle;
#[cfg(feature = "builtins")]
use crate::gen_::torque_generated::csa_types::{
    TorqueStructIteratorRecord, TorqueStructKeyIndexPair, TorqueStructKeyValueIndexTuple, TorqueStructKeyValuePair,
    TorqueStructOrderedHashSetIndexPair,
};
#[cfg(feature = "builtins")]
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
#[cfg(feature = "builtins")]
use crate::lib::functional::{
    __policy_func_150, function_89, function_91, function_96, function_97, function_98, function_99,
};
#[cfg(feature = "builtins")]
use crate::lib::tuple::{
    TupleIntPtrTTNode, TupleIntPtrTTNodeRefJSAny, TupleIntPtrTTNodeRefObject, TupleIntPtrTTNodeRefOrderedHashMap,
    TupleIntPtrTTNodeRefOrderedHashSet,
};
#[cfg(feature = "builtins")]
use crate::lib::utility::PairObjectTNodeStr;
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
    SOURCE_LOCATION_IMPL_100_VALUE, SOURCE_LOCATION_IMPL_1011_VALUE, SOURCE_LOCATION_IMPL_1024_VALUE,
    SOURCE_LOCATION_IMPL_1046_VALUE, SOURCE_LOCATION_IMPL_1047_VALUE, SOURCE_LOCATION_IMPL_1059_VALUE,
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_1081_VALUE, SOURCE_LOCATION_IMPL_1104_VALUE,
    SOURCE_LOCATION_IMPL_1108_VALUE, SOURCE_LOCATION_IMPL_1128_VALUE, SOURCE_LOCATION_IMPL_1145_VALUE,
    SOURCE_LOCATION_IMPL_1162_VALUE, SOURCE_LOCATION_IMPL_1177_VALUE, SOURCE_LOCATION_IMPL_1211_VALUE,
    SOURCE_LOCATION_IMPL_1213_VALUE, SOURCE_LOCATION_IMPL_1224_VALUE, SOURCE_LOCATION_IMPL_1234_VALUE,
    SOURCE_LOCATION_IMPL_123_VALUE, SOURCE_LOCATION_IMPL_1257_VALUE, SOURCE_LOCATION_IMPL_1266_VALUE,
    SOURCE_LOCATION_IMPL_1299_VALUE, SOURCE_LOCATION_IMPL_1326_VALUE, SOURCE_LOCATION_IMPL_1328_VALUE,
    SOURCE_LOCATION_IMPL_1332_VALUE, SOURCE_LOCATION_IMPL_1349_VALUE, SOURCE_LOCATION_IMPL_1357_VALUE,
    SOURCE_LOCATION_IMPL_1370_VALUE, SOURCE_LOCATION_IMPL_1373_VALUE, SOURCE_LOCATION_IMPL_138_VALUE,
    SOURCE_LOCATION_IMPL_1394_VALUE, SOURCE_LOCATION_IMPL_1396_VALUE, SOURCE_LOCATION_IMPL_1402_VALUE,
    SOURCE_LOCATION_IMPL_1410_VALUE, SOURCE_LOCATION_IMPL_1437_VALUE, SOURCE_LOCATION_IMPL_1439_VALUE,
    SOURCE_LOCATION_IMPL_1461_VALUE, SOURCE_LOCATION_IMPL_1468_VALUE, SOURCE_LOCATION_IMPL_1471_VALUE,
    SOURCE_LOCATION_IMPL_1488_VALUE, SOURCE_LOCATION_IMPL_1508_VALUE, SOURCE_LOCATION_IMPL_1514_VALUE,
    SOURCE_LOCATION_IMPL_1520_VALUE, SOURCE_LOCATION_IMPL_1567_VALUE, SOURCE_LOCATION_IMPL_159_VALUE,
    SOURCE_LOCATION_IMPL_1626_VALUE, SOURCE_LOCATION_IMPL_1659_VALUE, SOURCE_LOCATION_IMPL_1664_VALUE,
    SOURCE_LOCATION_IMPL_171_VALUE, SOURCE_LOCATION_IMPL_1728_VALUE, SOURCE_LOCATION_IMPL_1744_VALUE,
    SOURCE_LOCATION_IMPL_1769_VALUE, SOURCE_LOCATION_IMPL_1788_VALUE, SOURCE_LOCATION_IMPL_1795_VALUE,
    SOURCE_LOCATION_IMPL_1802_VALUE, SOURCE_LOCATION_IMPL_1807_VALUE, SOURCE_LOCATION_IMPL_1839_VALUE,
    SOURCE_LOCATION_IMPL_1851_VALUE, SOURCE_LOCATION_IMPL_1862_VALUE, SOURCE_LOCATION_IMPL_1877_VALUE,
    SOURCE_LOCATION_IMPL_1880_VALUE, SOURCE_LOCATION_IMPL_189_VALUE, SOURCE_LOCATION_IMPL_1917_VALUE,
    SOURCE_LOCATION_IMPL_1948_VALUE, SOURCE_LOCATION_IMPL_1956_VALUE, SOURCE_LOCATION_IMPL_1972_VALUE,
    SOURCE_LOCATION_IMPL_1979_VALUE, SOURCE_LOCATION_IMPL_1995_VALUE, SOURCE_LOCATION_IMPL_2006_VALUE,
    SOURCE_LOCATION_IMPL_2014_VALUE, SOURCE_LOCATION_IMPL_2032_VALUE, SOURCE_LOCATION_IMPL_203_VALUE,
    SOURCE_LOCATION_IMPL_223_VALUE, SOURCE_LOCATION_IMPL_231_VALUE, SOURCE_LOCATION_IMPL_270_VALUE,
    SOURCE_LOCATION_IMPL_281_VALUE, SOURCE_LOCATION_IMPL_311_VALUE, SOURCE_LOCATION_IMPL_315_VALUE,
    SOURCE_LOCATION_IMPL_327_VALUE, SOURCE_LOCATION_IMPL_330_VALUE, SOURCE_LOCATION_IMPL_334_VALUE,
    SOURCE_LOCATION_IMPL_346_VALUE, SOURCE_LOCATION_IMPL_360_VALUE, SOURCE_LOCATION_IMPL_367_VALUE,
    SOURCE_LOCATION_IMPL_373_VALUE, SOURCE_LOCATION_IMPL_374_VALUE, SOURCE_LOCATION_IMPL_386_VALUE,
    SOURCE_LOCATION_IMPL_38_VALUE, SOURCE_LOCATION_IMPL_391_VALUE, SOURCE_LOCATION_IMPL_3_VALUE,
    SOURCE_LOCATION_IMPL_43_VALUE, SOURCE_LOCATION_IMPL_440_VALUE, SOURCE_LOCATION_IMPL_447_VALUE,
    SOURCE_LOCATION_IMPL_457_VALUE, SOURCE_LOCATION_IMPL_461_VALUE, SOURCE_LOCATION_IMPL_475_VALUE,
    SOURCE_LOCATION_IMPL_489_VALUE, SOURCE_LOCATION_IMPL_495_VALUE, SOURCE_LOCATION_IMPL_532_VALUE,
    SOURCE_LOCATION_IMPL_540_VALUE, SOURCE_LOCATION_IMPL_544_VALUE, SOURCE_LOCATION_IMPL_548_VALUE,
    SOURCE_LOCATION_IMPL_555_VALUE, SOURCE_LOCATION_IMPL_561_VALUE, SOURCE_LOCATION_IMPL_575_VALUE,
    SOURCE_LOCATION_IMPL_577_VALUE, SOURCE_LOCATION_IMPL_585_VALUE, SOURCE_LOCATION_IMPL_593_VALUE,
    SOURCE_LOCATION_IMPL_594_VALUE, SOURCE_LOCATION_IMPL_600_VALUE, SOURCE_LOCATION_IMPL_603_VALUE,
    SOURCE_LOCATION_IMPL_634_VALUE, SOURCE_LOCATION_IMPL_643_VALUE, SOURCE_LOCATION_IMPL_681_VALUE,
    SOURCE_LOCATION_IMPL_701_VALUE, SOURCE_LOCATION_IMPL_702_VALUE, SOURCE_LOCATION_IMPL_706_VALUE,
    SOURCE_LOCATION_IMPL_707_VALUE, SOURCE_LOCATION_IMPL_719_VALUE, SOURCE_LOCATION_IMPL_722_VALUE,
    SOURCE_LOCATION_IMPL_723_VALUE, SOURCE_LOCATION_IMPL_763_VALUE, SOURCE_LOCATION_IMPL_803_VALUE,
    SOURCE_LOCATION_IMPL_806_VALUE, SOURCE_LOCATION_IMPL_821_VALUE, SOURCE_LOCATION_IMPL_834_VALUE,
    SOURCE_LOCATION_IMPL_837_VALUE, SOURCE_LOCATION_IMPL_857_VALUE, SOURCE_LOCATION_IMPL_864_VALUE,
    SOURCE_LOCATION_IMPL_872_VALUE, SOURCE_LOCATION_IMPL_886_VALUE, SOURCE_LOCATION_IMPL_900_VALUE,
    SOURCE_LOCATION_IMPL_905_VALUE, SOURCE_LOCATION_IMPL_923_VALUE, SOURCE_LOCATION_IMPL_929_VALUE,
    SOURCE_LOCATION_IMPL_966_VALUE, SOURCE_LOCATION_IMPL_984_VALUE,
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
    AllocationFlag, CodeStubArguments, CodeStubAssembler, DescriptorIndexNameValue, IndexAdvanceMode,
    PrototypeCheckAssembler, SlackTrackingMode,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::define_code_stub_assembler_macros::{bind_2, bind_3};
#[cfg(feature = "builtins")]
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_21, ArrayIncludesHoleyDoublesDescriptorParameterIndices_47,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_48, ArrayIncludesHoleyDoublesDescriptorParameterIndices_49,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_50, ArrayIncludesHoleyDoublesDescriptorParameterIndices_52,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_60, ArrayIncludesHoleyDoublesDescriptorParameterIndices_62,
};
#[cfg(feature = "v8")]
use crate::instance_types;
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::experimental::redline::commands::selftest_selection;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::source_location::{
    CallValue, CallValue_3, NextSkipHashTableHolesValue, TryLookupOrderedHashTableIndexValue, source_location,
};
#[cfg(feature = "v8")]
use crate::src::base::bit_field::BitFieldBool3U32;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineType;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    TNode, TNodeNumber, TNodeTheHole, Uint32T, Word32T, Word64T, WordT,
};
#[cfg(feature = "v8")]
use crate::src::common::message_template::MessageTemplate;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, Parameter, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast_2,
    cast_4,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::execution::protectors::Protectors;
#[cfg(feature = "v8")]
use crate::src::heap::factory::Factory;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::FactoryBase;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunkFlag;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_KEY_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTableBase,
    ObjectHashTableShapeBase,
};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::THIN_STRING_TAG_BIT;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_collection::{
    JSCollection, JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
#[cfg(feature = "v8")]
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{HASH_BITS, Object, WriteBarrierMode};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::{Boolean, True, Undefined};
#[cfg(feature = "v8")]
use crate::src::objects::ordered_hash_table::{
    CLEARED_TABLE_SENTINEL, HashTableStartIndex, INITIAL_CAPACITY, NOT_FOUND, NumberOfElementsOffset, OrderedHashMap,
    OrderedHashSet, OrderedHashTable,
};
#[cfg(feature = "v8")]
use crate::src::objects::property_cell::PropertyCell;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String, ThinString};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::ReadOnly;
#[cfg(feature = "v8")]
use crate::src::objects::union::{
    UnionBigInt_2, UnionHeapNumberArrayList, UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionObject,
};
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler {
    pub vptr: *const rt::Table,
    pub base: CodeStubAssembler,
}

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
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(&raw mut (*this).base, state);
        (*this).vptr = &raw const BASE_COLLECTIONS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(&raw mut (*this).base); }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerVariant {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn variant(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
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
        type_info: std::ptr::null(),
        slots: BaseCollectionsAssemblerVtable {
            destroy: BaseCollectionsAssembler::destroy,
            delete: |p0| unsafe {
                BaseCollectionsAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BaseCollectionsAssembler::destroy(this as *mut BaseCollectionsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        BaseCollectionsAssembler::construct(this as *mut BaseCollectionsAssembler, state);
        (*this).base.vptr = &raw const COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Methods after this point should really be protected but are exposed for
    /// Torque.
    #[inline]
    pub unsafe fn unsafe_store_value_in_ordered_hash_map_entry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::store_value_in_ordered_hash_map_entry(this, table, value, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn add_new_to_ordered_hash_set(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<UnionHeapNumberBigInt>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
    ) {
        rt::object!(
            function_99,
            store_at_new_entry =
                function_99::construct::<AddNewToOrderedHashSetClosure>(AddNewToOrderedHashSetClosure {
                    this_: this,
                    key
                })
        );
        Self::add_new_to_ordered_hash_table(this, table, key, number_of_buckets, occupancy, store_at_new_entry);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNewToOrderedHashSetClosure {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: TNode<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl AddNewToOrderedHashSetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_key_in_ordered_hash_set_entry(
            (*this).this_,
            table,
            TNode::<Object>::from_t_node_js_any((*this).key),
            entry_start,
        );
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn unsafe_store_key_value_in_ordered_hash_map_entry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::store_key_value_in_ordered_hash_map_entry(this, table, key, value, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn unsafe_store_key_in_ordered_hash_set_entry(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::store_key_in_ordered_hash_set_entry(this, table, key, entry, CheckBounds::DebugOnly);
    }

    #[inline]
    pub unsafe fn unsafe_load_value_from_ordered_hash_map_entry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
    ) -> TNode<UnionHeapNumberArrayList> {
        Self::load_value_from_ordered_hash_map_entry(this, table, entry, CheckBounds::DebugOnly)
    }

    #[inline]
    pub unsafe fn unsafe_load_key_from_ordered_hash_table_entry<CollectionType: Copy, const N: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
    ) -> TNode<UnionHeapNumberBigInt>
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        Self::load_key_from_ordered_hash_table_entry::<CollectionType, N>(this, table, entry, CheckBounds::DebugOnly)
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
        this: *mut Self,
        table: TNode<CollectionType>,
        hash: TNode<Uint32T>,
        key_compare: *const function_97,
        entry_start_position: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        // Get the index of the bucket.
        let number_of_buckets = CodeStubAssembler::positive_smi_to_uint32(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                    OrderedHashTable::<CollectionType, N>::number_of_buckets_index::<M>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let bucket = CodeAssembler::word32_and_uint32_t(
            &raw mut (*this).base.base.base_code_assembler,
            hash,
            CodeAssembler::uint32_sub(
                &raw mut (*this).base.base.base_code_assembler,
                number_of_buckets,
                CodeAssembler::uint32_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
        );
        let first_entry = CodeStubAssembler::smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element(
                    &raw mut (*this).base.base,
                    <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                    CodeAssembler::signed_word_t(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                            &raw mut (*this).base.base.base_code_assembler,
                            TNode::<Word32T>::from_t_node_uint32_t(bucket),
                        )),
                    ),
                    <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                        .wrapping_mul(TAGGED_SIZE),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let number_of_buckets_intptr = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(number_of_buckets),
            )),
        );
        // Walk the bucket chain.
        rt::object!(
            if_key_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let entry_start: TNode<IntPtrT>;
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(first_entry, &raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[
                            var_entry as *mut CodeAssemblerVariable,
                            entry_start_position as *mut CodeAssemblerVariable
                        ] as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                continue_next_entry = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
            bind_2!(this, loop_);
            // If the entry index is the not-found sentinel, we are done.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        NOT_FOUND as isize,
                    )),
                )),
                not_found,
                GotoHint::None,
            );
            // Make sure the entry index is within range.
            // Compute the index of the entry relative to kHashTableStartIndex.
            entry_start = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::int_ptr_mul(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, K as isize),
                ),
                number_of_buckets_intptr,
            );
            // Load the key from the entry.
            let candidate_key =
                TNode::<Object>::from_t_node_js_any(Self::unsafe_load_key_from_ordered_hash_table_entry::<
                    CollectionType,
                    N,
                >(this, table, entry_start));
            function_97::call_object(key_compare, candidate_key, if_key_found, continue_next_entry);
            bind_2!(this, continue_next_entry);
            // Load the index of the next entry in the bucket chain.
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_entry,
                CodeStubAssembler::smi_untag(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeStubAssembler::unsafe_load_fixed_array_element(
                            &raw mut (*this).base.base,
                            <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                            entry_start,
                            <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                                .wrapping_add(L)
                                .wrapping_mul(TAGGED_SIZE),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        }
        bind_2!(this, if_key_found);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(entry_start_position, entry_start);
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, entry_found);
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
        this: *mut Self,
        table: TNode<CollectionType>,
        mut smi_key: TNode<Smi>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let key_untagged = CodeStubAssembler::smi_untag(&raw mut (*this).base.base, smi_key);
        let hash = CodeAssembler::unsigned(
            &raw mut (*this).base.base.base_code_assembler,
            Self::compute_unseeded_hash(this, key_untagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            result,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(hash),
                )),
            ),
        );
        {
            rt::temp!(t, function_97);
            function_97::construct::<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>(
                t.p(),
                FindOrderedHashTableEntryForSmiKeyClosure::<CollectionType> {
                    this_: this,
                    smi_key: &raw mut smi_key,
                    _of: std::marker::PhantomData,
                },
            );
            Self::find_ordered_hash_table_entry::<CollectionType, N, M, K, L>(
                this,
                table,
                hash,
                t.live(),
                result,
                entry_found,
                not_found,
            );
        }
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
        this: *mut Self,
        table: TNode<CollectionType>,
        mut key_tagged: TNode<String>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = CodeStubAssembler::load_name_hash_assume_computed(
            &raw mut (*this).base.base,
            TNode::<Name>::from_t_node_string(key_tagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            result,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(hash),
                )),
            ),
        );
        {
            rt::temp!(t, function_97);
            function_97::construct::<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>(
                t.p(),
                FindOrderedHashTableEntryForStringKeyClosure::<CollectionType> {
                    this_: this,
                    key_tagged: &raw mut key_tagged,
                    _of: std::marker::PhantomData,
                },
            );
            Self::find_ordered_hash_table_entry::<CollectionType, N, M, K, L>(
                this,
                table,
                hash,
                t.live(),
                result,
                entry_found,
                not_found,
            );
        }
    }

    pub unsafe fn find_ordered_hash_table_entry_for_heap_number_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        table: TNode<CollectionType>,
        key_heap_number: TNode<HeapNumber>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = Self::call_get_hash_raw(this, TNode::<HeapObject>::from_t_node_heap_number(key_heap_number));
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            result,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(hash),
                )),
            ),
        );
        let key_float = CodeStubAssembler::load_heap_number_value(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_heap_number(key_heap_number),
        );
        {
            rt::temp!(t, function_97);
            function_97::construct::<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>(
                t.p(),
                FindOrderedHashTableEntryForHeapNumberKeyClosure::<CollectionType> {
                    this_: this,
                    key_float: &raw const key_float,
                    _of: std::marker::PhantomData,
                },
            );
            Self::find_ordered_hash_table_entry::<CollectionType, N, M, K, L>(
                this,
                table,
                hash,
                t.live(),
                result,
                entry_found,
                not_found,
            );
        }
    }

    pub unsafe fn find_ordered_hash_table_entry_for_bigint_key<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        table: TNode<CollectionType>,
        mut key_big_int: TNode<BigInt>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = Self::call_get_hash_raw(this, TNode::<HeapObject>::from_t_node_bigint(key_big_int));
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            result,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(hash),
                )),
            ),
        );
        {
            rt::temp!(t, function_97);
            function_97::construct::<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>(
                t.p(),
                FindOrderedHashTableEntryForBigIntKeyClosure::<CollectionType> {
                    this_: this,
                    key_big_int: &raw mut key_big_int,
                    _of: std::marker::PhantomData,
                },
            );
            Self::find_ordered_hash_table_entry::<CollectionType, N, M, K, L>(
                this,
                table,
                hash,
                t.live(),
                result,
                entry_found,
                not_found,
            );
        }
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
        this: *mut Self,
        table: TNode<CollectionType>,
        mut key_heap_object: TNode<HeapObject>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) where
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        let hash = Self::get_hash(this, key_heap_object);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            result,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(hash),
                )),
            ),
        );
        {
            rt::temp!(t, function_97);
            function_97::construct::<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>(
                t.p(),
                FindOrderedHashTableEntryForOtherKeyClosure::<CollectionType> {
                    this_: this,
                    key_heap_object: &raw mut key_heap_object,
                    _of: std::marker::PhantomData,
                },
            );
            Self::find_ordered_hash_table_entry::<CollectionType, N, M, K, L>(
                this,
                table,
                hash,
                t.live(),
                result,
                entry_found,
                not_found,
            );
        }
    }

    pub unsafe fn next_skip_hash_table_holes<TableType: Copy, const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        table: TNode<TableType>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TupleIntPtrTTNode
    where
        TNode<HeapObject>: New<TNode<TableType>, TableType>,
        OrderedHashTable<TableType, N>: NumberOfElementsOffset + HashTableStartIndex,
        TNode<FixedArray>: New<TNode<TableType>, TableType>,
        TableType: NextSkipHashTableHolesValue,
    {
        // Compute the used capacity for the {table}.
        let number_of_buckets = CodeStubAssembler::load_and_untag_to_word32_object_field(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            OrderedHashTable::<TableType, N>::number_of_buckets_offset::<M>(),
        );
        let number_of_elements = CodeStubAssembler::load_and_untag_to_word32_object_field(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            <OrderedHashTable<TableType, N> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let number_of_deleted_elements = CodeStubAssembler::load_and_untag_to_word32_object_field(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<TableType>, TableType>>::new(table),
            OrderedHashTable::<TableType, N>::number_of_deleted_elements_offset::<M>(),
        );
        let used_capacity = CodeAssembler::int32_add(
            &raw mut (*this).base.base.base_code_assembler,
            number_of_elements,
            number_of_deleted_elements,
        );
        Self::next_skip_hash_table_holes_int32_t::<TableType, K, N>(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        )
    }

    pub unsafe fn next_skip_hash_table_holes_int32_t<TableType: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        table: TNode<TableType>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TupleIntPtrTTNode
    where
        TNode<FixedArray>: New<TNode<TableType>, TableType>,
        OrderedHashTable<TableType, M>: HashTableStartIndex,
        TableType: NextSkipHashTableHolesValue,
    {
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_index = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeStubAssembler::truncate_int_ptr_to_int32(&raw mut (*this).base.base, index),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var_index)),
                TNode::<Word32T>::from_t_node_int32_t(used_capacity),
            )),
            if_end,
            GotoHint::None,
        );
        let entry_start_position = CodeAssembler::int32_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int32_mul(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, N),
            ),
            number_of_buckets,
        );
        let entry_key = Self::unsafe_load_key_from_ordered_hash_table_entry::<TableType, M>(
            this,
            table,
            CodeStubAssembler::change_positive_int32_to_int_ptr(&raw mut (*this).base.base, entry_start_position),
        );
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_index,
            CodeAssembler::int32_add(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_hash_table_hole(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_js_any(entry_key),
                SourceLocation::current(source_location {
                    __ptr: <TableType as NextSkipHashTableHolesValue>::value().p(),
                }),
            )),
            loop_,
            done_loop,
            BranchHint::None,
        );
        bind_2!(this, done_loop);
        let a = CodeStubAssembler::change_positive_int32_to_int_ptr(&raw mut (*this).base.base, entry_start_position);
        let a_2 = CodeStubAssembler::change_positive_int32_to_int_ptr(
            &raw mut (*this).base.base,
            TypedCodeAssemblerVariable::<Int32T>::value(var_index),
        );
        TupleIntPtrTTNode::with_u(entry_key, a, a_2)
    }

    /// Direct iteration helpers.
    pub unsafe fn next_key_index_pair_unmodified_table<CollectionType: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, M>: HashTableStartIndex,
        CollectionType: NextSkipHashTableHolesValue,
    {
        // Unmodified tables do not have transitions.
        let mut key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = Self::next_skip_hash_table_holes_int32_t::<CollectionType, N, M>(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        );
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut key,
                &raw mut entry_start_position,
                &raw mut next_index,
            ),
            &raw mut t,
        );
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn next_key_index_pair<CollectionType: Copy, const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair
    where
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: NumberOfElementsOffset + HashTableStartIndex,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        CollectionType: NextSkipHashTableHolesValue,
    {
        let mut key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = Self::next_skip_hash_table_holes::<CollectionType, N, M, K>(this, table, index, if_end);
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut key,
                &raw mut entry_start_position,
                &raw mut next_index,
            ),
            &raw mut t,
        );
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
        this: *mut Self,
        table: TNode<CollectionType>,
        key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
        grow: *const function_2<TNode<CollectionType>>,
        store_at_new_entry: *const function_5<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>,
        store_at_existing_entry: *const function_5<
            *const __policy_storage,
            *mut TNode<CollectionType>,
            *mut TNode<IntPtrT>,
        >,
    ) -> TNode<CollectionType>
    where
        CollectionType: TryLookupOrderedHashTableIndexValue,
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, M>: HashTableStartIndex + NumberOfElementsOffset,
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
    {
        rt::object!(
            TypedCodeAssemblerVariable<CollectionType>,
            table_var = TypedCodeAssemblerVariable::<CollectionType>::construct_with_initial_value::<N>(
                table,
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            entry_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::try_lookup_ordered_hash_table_index::<CollectionType, M, K, L, N2>(
            this,
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
        );
        bind_2!(this, entry_found);
        // If we found the entry, we just store the value there.
        function_5::<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>::call(
            store_at_existing_entry,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        rt::object!(
            no_hash = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            add_entry = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            store_new_entry = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        bind_2!(this, not_found);
        // If the key is a Smi, we know the hash has been computed.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                ),
            )),
            add_entry,
            GotoHint::None,
        );
        // If we have a hash code, we can start adding the new entry.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    entry_start_position_or_hash,
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
            )),
            add_entry,
            GotoHint::None,
        );
        // Otherwise, go to runtime to compute the hash code.
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            entry_start_position_or_hash,
            CodeStubAssembler::smi_untag(
                &raw mut (*this).base.base,
                Self::call_get_or_create_hash_raw(
                    this,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, add_entry);
        bind_2!(this, add_entry);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            number_of_buckets = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            occupancy = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        // Check we have enough space for the entry.
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            number_of_buckets,
            CodeStubAssembler::positive_smi_untag(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                        &raw mut (*this).base.base,
                        <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                        OrderedHashTable::<CollectionType, M>::number_of_buckets_index::<K>(),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let capacity = CodeAssembler::word_shl_word_t_i32(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets)),
            1,
        );
        let number_of_elements = CodeStubAssembler::load_and_untag_positive_smi_object_field(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
            <OrderedHashTable<CollectionType, M> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let number_of_deleted = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
                    OrderedHashTable::<CollectionType, M>::number_of_deleted_elements_offset::<K>(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            occupancy,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                number_of_elements,
                number_of_deleted,
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy)),
                capacity,
            )),
            store_new_entry,
            GotoHint::None,
        );
        // We do not have enough space, grow the table and reload the relevant
        // fields.
        TypedCodeAssemblerVariable::<CollectionType>::assign(
            table_var,
            function_2::<TNode<CollectionType>>::call(grow),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            number_of_buckets,
            CodeStubAssembler::positive_smi_untag(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                        &raw mut (*this).base.base,
                        <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(
                            TypedCodeAssemblerVariable::<CollectionType>::value(table_var),
                        ),
                        OrderedHashTable::<CollectionType, M>::number_of_buckets_index::<K>(),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let new_number_of_elements = CodeStubAssembler::load_and_untag_positive_smi_object_field(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(TypedCodeAssemblerVariable::<
                CollectionType,
            >::value(table_var)),
            <OrderedHashTable<CollectionType, M> as NumberOfElementsOffset>::number_of_elements_offset(),
        );
        let new_number_of_deleted = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(
                        TypedCodeAssemblerVariable::<CollectionType>::value(table_var),
                    ),
                    OrderedHashTable::<CollectionType, M>::number_of_deleted_elements_offset::<K>(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            occupancy,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                new_number_of_elements,
                new_number_of_deleted,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, store_new_entry);
        bind_2!(this, store_new_entry);
        Self::store_ordered_hash_table_new_entry::<CollectionType, M, L, N2>(
            this,
            TypedCodeAssemblerVariable::<CollectionType>::value(table_var),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets),
            TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy),
            store_at_new_entry,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<CollectionType>::value(table_var)
    }

    /// Generates code to store a new entry into {table}, connecting to the bucket
    /// chain, and updating the bucket head. {store_new_entry} is called to
    /// generate the code to store the payload (e.g., the key and value for
    /// OrderedHashMap).
    pub unsafe fn store_ordered_hash_table_new_entry<CollectionType: Copy, const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        hash: TNode<IntPtrT>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
        store_at_new_entry: *const function_5<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>,
    ) where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex + NumberOfElementsOffset,
        TNode<HeapObject>: New<TNode<CollectionType>, CollectionType>,
    {
        let bucket = CodeAssembler::word_and(
            &raw mut (*this).base.base.base_code_assembler,
            hash,
            CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base.base_code_assembler,
                number_of_buckets,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
        );
        let bucket_entry =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element(
                    &raw mut (*this).base.base,
                    <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                    bucket,
                    <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                        .wrapping_mul(TAGGED_SIZE),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Store the entry elements.
        let entry_start = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_mul(
                &raw mut (*this).base.base.base_code_assembler,
                occupancy,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, M as isize),
            ),
            number_of_buckets,
        );
        function_5::<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>::call(
            store_at_new_entry,
            table,
            entry_start,
        );
        // Connect the element to the bucket chain.
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t(
            &raw mut (*this).base.base,
            <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
            entry_start,
            bucket_entry,
            TAGGED_SIZE.wrapping_mul(
                <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index().wrapping_add(K),
            ),
        );
        // Update the bucket head.
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t(
            &raw mut (*this).base.base,
            <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
            bucket,
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, occupancy),
            <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index()
                .wrapping_mul(TAGGED_SIZE),
        );
        // Bump the elements count.
        let number_of_elements =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
                    <OrderedHashTable<CollectionType, N> as NumberOfElementsOffset>::number_of_elements_offset(),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            <TNode<HeapObject> as New<TNode<CollectionType>, CollectionType>>::new(table),
            <OrderedHashTable<CollectionType, N> as NumberOfElementsOffset>::number_of_elements_offset(),
            CodeStubAssembler::smi_add(
                &raw mut (*this).base.base,
                number_of_elements,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
            ),
        );
    }

    /// Load payload (key or value) from {table} at {entry}.
    pub unsafe fn load_key_from_ordered_hash_table_entry<CollectionType: Copy, const N: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<UnionHeapNumberBigInt>
    where
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                &raw mut (*this).base.base,
                <TNode<FixedArray> as New<TNode<CollectionType>, CollectionType>>::new(table),
                entry,
                TAGGED_SIZE.wrapping_mul(
                    <OrderedHashTable<CollectionType, N> as HashTableStartIndex>::hash_table_start_index(),
                ),
                check_bounds,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn try_lookup_ordered_hash_table_index<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        table: TNode<CollectionType>,
        key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_entry_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) where
        CollectionType: TryLookupOrderedHashTableIndexValue,
        __policy_func_150: Construct_7<FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForStringKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>>
            + Construct_7<FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>>,
        TNode<FixedArray>: New<TNode<CollectionType>, CollectionType>,
        OrderedHashTable<CollectionType, N>: HashTableStartIndex,
    {
        rt::object!(
            if_key_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_heap_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_minus_0 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                ),
            )),
            if_key_smi,
            GotoHint::None,
        );
        let key_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_map(key_map),
                SourceLocation::current(source_location {
                    __ptr: <CollectionType as TryLookupOrderedHashTableIndexValue>::value().p(),
                }),
            )),
            if_key_heap_number,
            GotoHint::None,
        );
        let key_instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, key_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(key_instance_type),
            )),
            if_key_string,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(key_instance_type),
            )),
            if_key_bigint,
            GotoHint::None,
        );
        Self::find_ordered_hash_table_entry_for_other_key::<CollectionType, N, M, K, L>(
            this,
            table,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            result,
            if_entry_found,
            if_not_found,
        );
        bind_2!(this, if_key_string);
        {
            rt::object!(
                if_unique = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_not_thin = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_internalized_string_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(key_instance_type),
                )),
                if_unique,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::from_t_node_uint16_t(key_instance_type),
                    THIN_STRING_TAG_BIT,
                )),
                if_not_thin,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                key,
                TNode::<UnionHeapNumberBigInt>::from_t_node_string(CodeStubAssembler::load_object_field_string(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    offset_of!(ThinString, actual) as i32,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_unique);
            bind_2!(this, if_not_thin);
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                key,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        FunctionId::InternalizeString,
                        TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                            &raw mut (*this).base.base,
                        )),
                        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_unique);
            bind_2!(this, if_unique);
            Self::find_ordered_hash_table_entry_for_string_key::<CollectionType, N, M, K, L>(
                this,
                table,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_string_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                result,
                if_entry_found,
                if_not_found,
            );
        }
        bind_2!(this, if_key_heap_number);
        let number = CodeStubAssembler::load_heap_number_value(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                number,
                CodeAssembler::float64_constant(&raw mut (*this).base.base.base_code_assembler, 0.0),
            )),
            if_key_minus_0,
            GotoHint::None,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        Self::find_ordered_hash_table_entry_for_heap_number_key::<CollectionType, N, M, K, L>(
            this,
            table,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_number_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            result,
            if_entry_found,
            if_not_found,
        );
        bind_2!(this, if_key_minus_0);
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            key,
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                0,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_key_smi);
        bind_2!(this, if_key_smi);
        Self::find_ordered_hash_table_entry_for_smi_key::<CollectionType, N, M, K, L>(
            this,
            table,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapNumberBigInt,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        bind_2!(this, if_key_bigint);
        Self::find_ordered_hash_table_entry_for_bigint_key::<CollectionType, N, M, K, L>(
            this,
            table,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_bigint_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
                    rt::EMPTY.as_ptr(),
                ),
            ),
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
    unsafe fn destroy(this: *mut CollectionsBuiltinsAssembler) { CollectionsBuiltinsAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<CollectionsBuiltinsAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectionsBuiltinsAssemblerVtable {
            destroy: CollectionsBuiltinsAssembler::destroy,
            delete: |p0| unsafe {
                CollectionsBuiltinsAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashSet>, TNode<IntPtrT>> for AddNewToOrderedHashSetClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        AddNewToOrderedHashSetClosure::call(this, table, entry_start)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler {
    pub base: BaseCollectionsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BaseCollectionsAssembler::destroy(this as *mut BaseCollectionsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        BaseCollectionsAssembler::construct(this as *mut BaseCollectionsAssembler, state);
        (*this).base.vptr = &raw const WEAK_COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn get_entries_if_fast_collection_or_iterable(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: *mut TypedCodeAssemblerVariable<HeapObject>,
        var_number_of_elements: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_not_fast_collection: *mut CodeAssemblerLabel,
    ) {
        unreachable!()
    }

    #[inline]
    pub unsafe fn add_constructor_entries_from_fast_collection(
        this: *mut Self,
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
    unsafe fn destroy(this: *mut WeakCollectionsBuiltinsAssembler) { WeakCollectionsBuiltinsAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTIONS_BUILTINS_ASSEMBLER_VTABLE: rt::Const<
    (rt::VTable<WeakCollectionsBuiltinsAssemblerVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakCollectionsBuiltinsAssemblerVtable {
        destroy: WeakCollectionsBuiltinsAssembler::destroy,
        delete: |p0| unsafe {
            WeakCollectionsBuiltinsAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::allocate_table(
                p0,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Adds an entry to a collection.  For Maps, properly handles extracting the
    /// key and value from the entry (see LoadKeyValue()).
    pub unsafe fn add_constructor_entry(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        collection: TNode<UnionHeapNumberBigInt>,
        add_function: TNode<Object>,
        key_value: TNode<UnionHeapNumberBigInt>,
        if_may_have_side_effects: *mut CodeAssemblerLabel,
        if_exception: *mut CodeAssemblerLabel,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        rt::object!(
            handler = ScopedExceptionHandler::construct_code_assembler_label(
                &raw mut (*this).base.base_code_assembler,
                if_exception,
                var_exception
            )
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
            let pair: TorqueStructKeyValuePair = if !if_may_have_side_effects.is_null() {
                TorqueGeneratedExportedMacrosAssembler::LoadKeyValuePairNoSideEffects(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    key_value,
                    if_may_have_side_effects,
                )
            } else {
                TorqueGeneratedExportedMacrosAssembler::LoadKeyValuePair(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    key_value,
                )
            };
            let key_n = TNode::<Object>::from_t_node_js_any(pair.key);
            let value_n = TNode::<Object>::from_t_node_js_any(pair.value);
            CodeStubAssembler::call_js_any_t_node::<Object, Object>(
                &raw mut (*this).base,
                context,
                add_function,
                collection,
                key_n,
                value_n,
            );
        } else {
            CodeStubAssembler::call_js_any_js_any::<Object, UnionHeapNumberBigInt>(
                &raw mut (*this).base,
                context,
                add_function,
                collection,
                key_value,
            );
        }
    }

    /// Adds constructor entries to a collection.  Choosing a fast path when
    /// possible.
    pub unsafe fn add_constructor_entries(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        collection: TNode<UnionBigInt_2>,
        initial_entries: TNode<UnionHeapNumberBigInt>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_at_least_space_for = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_entries_table = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_mode = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    AddConstructorEntriesMode::Slow as i32
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_fast_js_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            allocate_table = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The slow path is taken if the initial add function is modified. This check
        // must precede the Set fast path below, which has the side effect of
        // exhausting {initial_entries} if it is a JSSetIterator.
        Self::goto_if_initial_add_function_modified(
            this,
            variant,
            native_context,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(collection),
            allocate_table,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    TNode::<Object>::from_t_node_js_any(initial_entries),
                ),
            ),
            if_fast_js_array,
            GotoHint::None,
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            ((**(this as *const *const BaseCollectionsAssemblerVtable)).get_entries_if_fast_collection_or_iterable)(
                this,
                variant as u32,
                rt::same_bytes(TNode::<Object>::from_t_node_js_any(initial_entries)),
                rt::same_bytes(context),
                var_entries_table,
                var_at_least_space_for,
                allocate_table,
            );
            TypedCodeAssemblerVariable::<Int32T>::assign(
                var_mode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    AddConstructorEntriesMode::FastCollection as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_table);
        } else {
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_table);
        }
        CodeStubAssembler::bind(&raw mut (*this).base, if_fast_js_array);
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_mode,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                AddConstructorEntriesMode::FastJSArray as i32,
            ),
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::WeakSet | BaseCollectionsAssemblerVariant::WeakMap) {
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_at_least_space_for,
                CodeStubAssembler::positive_smi_untag(
                    &raw mut (*this).base,
                    CodeStubAssembler::load_fast_js_array_length(
                        &raw mut (*this).base,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_array_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base_code_assembler,
                                initial_entries,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                ),
            );
        } else {
            // TODO(ishell): consider using array length for all collections
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_at_least_space_for,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, INITIAL_CAPACITY as isize),
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_table);
        rt::object!(
            TypedCodeAssemblerVariable<JSReceiver>,
            var_iterator_object = TypedCodeAssemblerVariable::<JSReceiver>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            from_fast_jsarray = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            from_fast_collection = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow_loop = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base, allocate_table);
        let table: TNode<HeapObject> = ((**(this as *const *const BaseCollectionsAssemblerVtable)).allocate_table)(
            this,
            variant as u32,
            rt::same_bytes(TypedCodeAssemblerVariable::<IntPtrT>::value(var_at_least_space_for)),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(collection),
            Self::get_table_offset(this, variant),
            TNode::<Object>::from_t_node_heap_object(table),
        );
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var_mode)),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        AddConstructorEntriesMode::FastCollection as i32,
                    )),
                )),
                from_fast_collection,
                GotoHint::None,
            );
        }
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var_mode)),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    AddConstructorEntriesMode::FastJSArray as i32,
                )),
            )),
            from_fast_jsarray,
            slow_loop,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base, from_fast_jsarray);
        {
            rt::object!(
                if_exception_during_fast_iteration = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let initial_entries_jsarray = CodeAssembler::unchecked_cast_t_node::<UnionHeapNumberBigInt, JSArray>(
                &raw mut (*this).base.base_code_assembler,
                initial_entries,
            );
            rt::object!(
                if_may_have_side_effects = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception_during_fast_iteration,
                        var_exception
                    )
                );
                Self::add_constructor_entries_from_fast_js_array(
                    this,
                    variant,
                    context,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(collection),
                    initial_entries_jsarray,
                    if_may_have_side_effects,
                    var_index,
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
            if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
                CodeStubAssembler::bind(&raw mut (*this).base, if_may_have_side_effects);
                TypedCodeAssemblerVariable::<Int32T>::assign(
                    var_mode,
                    CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        AddConstructorEntriesMode::Slow as i32,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocate_table);
            }
            CodeStubAssembler::bind(&raw mut (*this).base, if_exception_during_fast_iteration);
            // In case exception is thrown during collection population, materialize
            // the iteator and execute iterator closing protocol. It might be
            // non-trivial in case "return" callback is added somewhere in the
            // iterator's prototype chain.
            let next_index = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
            );
            TypedCodeAssemblerVariable::<JSReceiver>::assign(
                var_iterator_object,
                TNode::<JSReceiver>::from_t_node_js_array_iterator(
                    TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        CodeStubAssembler::load_native_context(&raw mut (*this).base, context),
                        TNode::<JSReceiver>::from_t_node_js_array(CodeAssembler::unchecked_cast_t_node::<
                            UnionHeapNumberBigInt,
                            JSArray,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            initial_entries,
                        )),
                        IterationKind::Values,
                        TNodeNumber::from_t_node_smi(CodeStubAssembler::smi_tag(&raw mut (*this).base, next_index)),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_exception);
        }
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            CodeStubAssembler::bind(&raw mut (*this).base, from_fast_collection);
            ((**(this as *const *const BaseCollectionsAssemblerVtable)).add_constructor_entries_from_fast_collection)(
                this,
                variant as u32,
                rt::same_bytes(TNode::<HeapObject>::from_t_node_js_any_not_smi(collection)),
                rt::same_bytes(TypedCodeAssemblerVariable::<HeapObject>::value(var_entries_table)),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        }
        CodeStubAssembler::bind(&raw mut (*this).base, slow_loop);
        Self::add_constructor_entries_from_iterable(
            this,
            variant,
            context,
            TNode::<Context>::from_t_node_native_context(native_context),
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(collection),
            initial_entries,
            if_exception,
            var_iterator_object,
            var_exception,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        CodeStubAssembler::bind(&raw mut (*this).base, if_exception);
        let message = TNode::<HeapObject>::from_t_node_the_hole_union(CodeStubAssembler::get_pending_message(
            &raw mut (*this).base,
        ));
        CodeStubAssembler::set_pending_message(
            &raw mut (*this).base,
            TNodeTheHole::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(&raw mut (*this).base)),
        );
        // iterator.next field is not used by IteratorCloseOnException.
        let iterator = TorqueStructIteratorRecord {
            object: TypedCodeAssemblerVariable::<JSReceiver>::value(var_iterator_object),
            next: TNode::<UnionHeapNumberBigInt>::new(),
        };
        TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            context,
            iterator.object,
        );
        CodeAssembler::call_runtime_function_id_object::<HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrowWithMessage,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
            message,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        CodeStubAssembler::bind(&raw mut (*this).base, exit);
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
        this: *mut Self,
        mut variant: BaseCollectionsAssemblerVariant,
        mut context: TNode<Context>,
        native_context: TNode<Context>,
        mut collection: TNode<UnionHeapNumberBigInt>,
        fast_jsarray: TNode<JSArray>,
        mut if_may_have_side_effects: *mut CodeAssemblerLabel,
        var_current_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    ) {
        let mut elements = CodeStubAssembler::load_elements(
            &raw mut (*this).base,
            TNode::<JSObject>::from_t_node_js_array(fast_jsarray),
        );
        let elements_kind = CodeStubAssembler::load_elements_kind(
            &raw mut (*this).base,
            TNode::<HeapObject>::from_t_node_js_array(fast_jsarray),
        );
        let mut add_func = Self::get_initial_add_function(this, variant, native_context);
        let length = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base,
            CodeStubAssembler::load_fast_js_array_length(&raw mut (*this).base, fast_jsarray),
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_doubles = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_smiorobjects = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(length),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            exit,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_fast_smi_or_tagged_elements_kind(
                &raw mut (*this).base,
                elements_kind,
            )),
            if_smiorobjects,
            if_doubles,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base, if_smiorobjects);
        let set_entry = BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
            this_: this,
            elements: &raw mut elements,
            variant: &raw mut variant,
            context: &raw mut context,
            collection: &raw mut collection,
            add_func: &raw mut add_func,
            if_may_have_side_effects: &raw mut if_may_have_side_effects,
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection.
        {
            rt::temp!(t, function_91);
            CodeStubAssembler::build_fast_loop_typed_code_assembler_variable(
                &raw mut (*this).base,
                var_current_index,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                length,
                {
                    function_91::construct::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>(
                        t.p(),
                        set_entry,
                    );
                    t.live()
                },
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        CodeStubAssembler::bind(&raw mut (*this).base, if_doubles);
        // A Map constructor requires entries to be arrays (ex. [key, value]),
        // so a FixedDoubleArray can never succeed.
        if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
            let element = Self::load_and_normalize_fixed_double_array_element(
                this,
                TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            );
            CodeStubAssembler::throw_type_error_object(
                &raw mut (*this).base,
                context,
                MessageTemplate::IteratorValueNotAnObject,
                optional::<TNode<Object>>::from_v_ref(element),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
        } else {
            let set_entry = BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
                this_: this,
                elements: &raw mut elements,
                variant: &raw mut variant,
                context: &raw mut context,
                collection: &raw mut collection,
                add_func: &raw mut add_func,
            };
            {
                rt::temp!(t, function_91);
                CodeStubAssembler::build_fast_loop_typed_code_assembler_variable(
                    &raw mut (*this).base,
                    var_current_index,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                    length,
                    {
                        function_91::construct::<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>(
                            t.p(),
                            set_entry,
                        );
                        t.live()
                    },
                    1,
                    CodeStubAssembler::NO_LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        }
        CodeStubAssembler::bind(&raw mut (*this).base, exit);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
    pub this_: *mut BaseCollectionsAssembler,
    pub elements: *mut TNode<FixedArrayBase>,
    pub variant: *mut BaseCollectionsAssemblerVariant,
    pub context: *mut TNode<Context>,
    pub collection: *mut TNode<UnionHeapNumberBigInt>,
    pub add_func: *mut TNode<JSFunction>,
    pub if_may_have_side_effects: *mut *mut CodeAssemblerLabel,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let element =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BaseCollectionsAssembler::load_and_normalize_fixed_array_element(
                    (*this).this_,
                    <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                            &raw mut (*(*this).this_).base.base_code_assembler,
                            *(*this).elements,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        BaseCollectionsAssembler::add_constructor_entry(
            (*this).this_,
            *(*this).variant,
            *(*this).context,
            *(*this).collection,
            TNode::<Object>::from_t_node_js_function(*(*this).add_func),
            element,
            *(*this).if_may_have_side_effects,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
    pub this_: *mut BaseCollectionsAssembler,
    pub elements: *mut TNode<FixedArrayBase>,
    pub variant: *mut BaseCollectionsAssemblerVariant,
    pub context: *mut TNode<Context>,
    pub collection: *mut TNode<UnionHeapNumberBigInt>,
    pub add_func: *mut TNode<JSFunction>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let entry =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BaseCollectionsAssembler::load_and_normalize_fixed_double_array_element(
                    (*this).this_,
                    TNode::<HeapObject>::from_t_node_fixed_array_base(*(*this).elements),
                    CodeAssembler::unchecked_cast_t_node::<IntPtrT, IntPtrT>(
                        &raw mut (*(*this).this_).base.base_code_assembler,
                        index,
                    ),
                ),
                rt::EMPTY.as_ptr(),
            ));
        BaseCollectionsAssembler::add_constructor_entry(
            (*this).this_,
            *(*this).variant,
            *(*this).context,
            *(*this).collection,
            TNode::<Object>::from_t_node_js_function(*(*this).add_func),
            entry,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

#[cfg(feature = "builtins")]
impl builtins_array_gen::Call<TNode<IntPtrT>, ()>
    for BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure::call(this, index)
    }
}

#[cfg(feature = "builtins")]
impl builtins_array_gen::Call<TNode<IntPtrT>, ()>
    for BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2::call(this, index)
    }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Adds constructor entries to a collection using the iterator protocol.
    pub unsafe fn add_constructor_entries_from_iterable(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        native_context: TNode<Context>,
        collection: TNode<UnionHeapNumberBigInt>,
        iterable: TNode<UnionHeapNumberBigInt>,
        if_exception: *mut CodeAssemblerLabel,
        var_iterator_object: *mut TypedCodeAssemblerVariable<JSReceiver>,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let add_func = Self::get_add_function(this, variant, context, collection);
        rt::object!(
            iterator_assembler =
                IteratorBuiltinsAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let iterator = IteratorBuiltinsAssembler::get_iterator(iterator_assembler, context, iterable);
        TypedCodeAssemblerVariable::<JSReceiver>::assign(var_iterator_object, iterator.object);
        let fast_iterator_result_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    native_context,
                    ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        CodeStubAssembler::bind(&raw mut (*this).base, loop_);
        let next = IteratorBuiltinsAssembler::iterator_step_code_assembler_label(
            iterator_assembler,
            context,
            &raw const iterator,
            exit,
            optional::<TNode<Map>>::from_v_ref(fast_iterator_result_map),
        );
        let next_value = IteratorBuiltinsAssembler::iterator_value(
            iterator_assembler,
            context,
            next,
            optional::<TNode<Map>>::from_v_ref(fast_iterator_result_map),
        );
        Self::add_constructor_entry(
            this,
            variant,
            context,
            collection,
            add_func,
            next_value,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            if_exception,
            var_exception,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        CodeStubAssembler::bind(&raw mut (*this).base, exit);
    }

    /// Gets root index for the name of the add/set function.
    pub unsafe fn get_add_function_name_index(this: *mut Self, variant: BaseCollectionsAssemblerVariant) -> RootIndex {
        match variant {
            BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap => RootIndex::kset_string,
            BaseCollectionsAssemblerVariant::Set | BaseCollectionsAssemblerVariant::WeakSet => RootIndex::kadd_string,
        }
    }

    /// Checks whether {collection}'s initial add/set function has been modified
    /// (depending on {variant}, loaded from {native_context}).
    pub unsafe fn goto_if_initial_add_function_modified(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<NativeContext>,
        collection: TNode<HeapObject>,
        if_modified: *mut CodeAssemblerLabel,
    ) {
        // TODO(jgruber): Investigate if this should also fall back to full prototype
        // verification.
        let mut property_to_check = DescriptorIndexNameValue {
            descriptor_index: JSCollection::ADD_FUNCTION_DESCRIPTOR_INDEX,
            name_root_index: Self::get_add_function_name_index(this, variant),
            expected_value_context_index: NO_CONTEXT_INDEX,
        };
        rt::object!(
            prototype_check_assembler = PrototypeCheckAssembler::construct(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                GOTO_IF_INITIAL_ADD_FUNCTION_MODIFIED_FLAGS,
                native_context,
                Self::get_initial_collection_prototype(
                    this,
                    variant,
                    TNode::<Context>::from_t_node_native_context(native_context)
                ),
                Vector::<DescriptorIndexNameValue>::with_data(&raw mut property_to_check, 1)
            )
        );
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base,
            CodeStubAssembler::load_map(&raw mut (*this).base, collection),
        ));
        rt::object!(
            if_unmodified = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        PrototypeCheckAssembler::check_and_branch(prototype_check_assembler, prototype, if_unmodified, if_modified);
        CodeStubAssembler::bind(&raw mut (*this).base, if_unmodified);
    }
}

/// TODO(jgruber): Investigate if this should also fall back to full prototype
/// verification.
#[cfg(feature = "builtins")]
pub const GOTO_IF_INITIAL_ADD_FUNCTION_MODIFIED_FLAGS: FlagsFooEnum =
    FlagsFooEnum { mask: 1, _of: std::marker::PhantomData };

pub const NO_CONTEXT_INDEX: i32 = -1;

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Constructs a collection instance. Choosing a fast path when possible.
    pub unsafe fn allocate_js_collection(
        this: *mut Self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        let is_target_unmodified = CodeStubAssembler::tagged_equal(
            &raw mut (*this).base,
            TNode::<UnionObject>::from_t_node_js_function(constructor),
            TNode::<UnionObject>::from_t_node_js_receiver(new_target),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1995_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<JSObject>>);
            rt::temp!(t_2, function_2<TNode<JSObject>>);
            function_2::<TNode<JSObject>>::construct::<BaseCollectionsAssemblerAllocateJSCollectionClosure_2>(
                t.p(),
                BaseCollectionsAssemblerAllocateJSCollectionClosure_2 { this_: this, constructor },
            );
            CodeStubAssembler::select::<JSObject, { PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT as u8 }>(
                &raw mut (*this).base,
                is_target_unmodified,
                t.live(),
                {
                    function_2::<TNode<JSObject>>::construct::<BaseCollectionsAssemblerAllocateJSCollectionClosure>(
                        t_2.p(),
                        BaseCollectionsAssemblerAllocateJSCollectionClosure {
                            this_: this,
                            context,
                            constructor,
                            new_target,
                        },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAllocateJSCollectionClosure_2 {
    pub this_: *mut BaseCollectionsAssembler,
    pub constructor: TNode<JSFunction>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAllocateJSCollectionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssembler::allocate_js_collection_fast((*this).this_, (*this).constructor)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerAllocateJSCollectionClosure {
    pub this_: *mut BaseCollectionsAssembler,
    pub context: TNode<Context>,
    pub constructor: TNode<JSFunction>,
    pub new_target: TNode<JSReceiver>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerAllocateJSCollectionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssembler::allocate_js_collection_slow(
            (*this).this_,
            (*this).context,
            (*this).constructor,
            (*this).new_target,
        )
    }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<JSObject>, 0> for BaseCollectionsAssemblerAllocateJSCollectionClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssemblerAllocateJSCollectionClosure_2::call(this)
    }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<JSObject>, 0> for BaseCollectionsAssemblerAllocateJSCollectionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssemblerAllocateJSCollectionClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Fast path for constructing a collection instance if the constructor
    /// function has not been modified.
    pub unsafe fn allocate_js_collection_fast(this: *mut Self, constructor: TNode<JSFunction>) -> TNode<JSObject> {
        let initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(&raw mut (*this).base, constructor),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::allocate_js_object_from_map(
            &raw mut (*this).base,
            initial_map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        )
    }

    /// Fallback for constructing a collection instance if the constructor function
    /// has been modified.
    pub unsafe fn allocate_js_collection_slow(
        this: *mut Self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        rt::object!(
            constructor_assembler = ConstructorBuiltinsAssembler::construct(CodeAssembler::state(
                &raw mut (*this).base.base_code_assembler
            ))
        );
        ConstructorBuiltinsAssembler::fast_new_object(constructor_assembler, context, constructor, new_target)
    }

    /// Main entry point for a collection constructor builtin.
    pub unsafe fn generate_constructor(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        constructor_function_name: Handle<String>,
        new_target: TNode<Object>,
        argc: TNode<IntPtrT>,
        context: TNode<Context>,
    ) {
        let iterable_arg: i32 = 0;
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base, argc));
        let iterable = CodeStubArguments::get_optional_argument_value_i32(args, iterable_arg);
        rt::object!(
            if_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base,
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_315_VALUE.p() }),
            )),
            if_undefined,
            GotoHint::None,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base, context);
        let collection = Self::allocate_js_collection(
            this,
            context,
            Self::get_constructor(this, variant, TNode::<Context>::from_t_node_native_context(native_context)),
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                new_target,
                rt::EMPTY.as_ptr(),
            )),
        );
        rt::object!(
            add_constructor_entries = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The empty case.
        //
        // This is handled specially to simplify add_constructor_entries, which is
        // complex and contains multiple fast paths.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                &raw mut (*this).base,
                TNode::<Object>::from_t_node_js_any(iterable),
            )),
            add_constructor_entries,
            GotoHint::None,
        );
        let table: TNode<HeapObject> = ((**(this as *const *const BaseCollectionsAssemblerVtable)).allocate_table)(
            this,
            variant as u32,
            rt::same_bytes(CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0)),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base,
            TNode::<HeapObject>::from_t_node_js_object(collection),
            Self::get_table_offset(this, variant),
            TNode::<Object>::from_t_node_heap_object(table),
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_object(collection));
        CodeStubAssembler::bind(&raw mut (*this).base, add_constructor_entries);
        Self::add_constructor_entries(
            this,
            variant,
            context,
            native_context,
            TNode::<UnionBigInt_2>::from_t_node_js_object(collection),
            iterable,
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_object(collection));
        CodeStubAssembler::bind(&raw mut (*this).base, if_undefined);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base,
            context,
            MessageTemplate::ConstructorNotFunction,
            optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(
                CodeAssembler::heap_constant_no_hole::<String>(
                    &raw mut (*this).base.base_code_assembler,
                    constructor_function_name,
                ),
            ),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
    }

    /// Retrieves the collection function that adds an entry. `set` for Maps and
    /// `add` for Sets.
    pub unsafe fn get_add_function(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        context: TNode<Context>,
        collection: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<Object> {
        let add_func_name = Handle::<String>::from_handle::<InternalizedString>(
            if matches!(variant, BaseCollectionsAssemblerVariant::Map | BaseCollectionsAssemblerVariant::WeakMap) {
                FactoryBase::<Factory>::set_string_2(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_code_assembler,
                )) as *mut FactoryBase<Factory>)
            } else {
                FactoryBase::<Factory>::add_string::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_code_assembler,
                )) as *mut FactoryBase<Factory>)
            },
        );
        let add_func = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base,
            context,
            collection,
            Handle::<Name>::from_handle::<String>(add_func_name),
        ));
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notcallable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base,
                TNode::<UnionHeapObject>::from_t_node_object(add_func),
            )),
            if_notcallable,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                &raw mut (*this).base,
                cast_2!(this, add_func),
            )),
            if_notcallable,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        CodeStubAssembler::bind(&raw mut (*this).base, if_notcallable);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base,
            context,
            MessageTemplate::PropertyNotFunction,
            optional::<TNode<Object>>::from_v_ref(add_func),
            optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(
                CodeAssembler::heap_constant_no_hole::<String>(
                    &raw mut (*this).base.base_code_assembler,
                    add_func_name,
                ),
            ),
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(collection),
        );
        CodeStubAssembler::bind(&raw mut (*this).base, exit);
        add_func
    }

    /// Retrieves the collection constructor function.
    pub unsafe fn get_constructor(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::JS_MAP_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::JS_SET_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::JS_WEAK_MAP_FUN_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::JS_WEAK_SET_FUN_INDEX as i32,
        };
        <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                native_context,
                index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Retrieves the initial collection function that adds an entry. Should only
    /// be called when it is certain that a collection prototype's map hasn't been
    /// changed.
    pub unsafe fn get_initial_add_function(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::MAP_SET_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::SET_ADD_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::WEAKMAP_SET_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::WEAKSET_ADD_INDEX as i32,
        };
        <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                native_context,
                index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Retrieves the offset to access the backing table from the collection.
    pub unsafe fn get_table_offset(this: *mut Self, variant: BaseCollectionsAssemblerVariant) -> i32 {
        match variant {
            BaseCollectionsAssemblerVariant::Map => offset_of!(JSMap, base.table) as i32,
            BaseCollectionsAssemblerVariant::Set => offset_of!(JSSet, base.table) as i32,
            BaseCollectionsAssemblerVariant::WeakMap => offset_of!(JSWeakMap, base.table) as i32,
            BaseCollectionsAssemblerVariant::WeakSet => offset_of!(JSWeakSet, base.table) as i32,
        }
    }

    /// https://tc39.es/ecma262/#sec-canbeheldweakly
    pub unsafe fn goto_if_cannot_be_held_weakly(
        this: *mut Self,
        obj: TNode<Object>,
        if_cannot_be_held_weakly: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            check_symbol_key = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_not_in_shared_space = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base,
                TNode::<UnionHeapObject>::from_t_node_object(obj),
            )),
            if_cannot_be_held_weakly,
            GotoHint::None,
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(
            &raw mut (*this).base,
            CodeStubAssembler::load_map(&raw mut (*this).base, cast_2!(this, obj)),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_instance_type(
                &raw mut (*this).base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            check_symbol_key,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_wasm_object_instance_type(
                &raw mut (*this).base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            check_not_in_shared_space,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        CodeStubAssembler::bind(&raw mut (*this).base, check_not_in_shared_space);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_page_flag_set(
                &raw mut (*this).base,
                CodeAssembler::bitcast_tagged_to_word(&raw mut (*this).base.base_code_assembler, obj),
                MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as i32,
            )),
            if_cannot_be_held_weakly,
            end,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base, check_symbol_key);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_symbol_instance_type(
                &raw mut (*this).base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            if_cannot_be_held_weakly,
            GotoHint::None,
        );
        let flags = TorqueGeneratedExportedMacrosAssembler::LoadSymbolFlags(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_symbol_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                obj,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(CodeAssembler::word32_and_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(flags),
                BitFieldBool3U32::MASK_BOOL as i32,
            )),
            if_cannot_be_held_weakly,
            end,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base, end);
    }

    /// Gets the initial prototype map for given collection {variant}.
    pub unsafe fn get_initial_collection_prototype(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
    ) -> TNode<Map> {
        let initial_prototype_index: i32 = match variant {
            BaseCollectionsAssemblerVariant::Map => ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::Set => ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakMap => ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32,
            BaseCollectionsAssemblerVariant::WeakSet => ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32,
        };
        <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                native_context,
                initial_prototype_index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Determines whether the collection's prototype has been modified.
    pub unsafe fn has_initial_collection_prototype(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        native_context: TNode<Context>,
        collection: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<BoolT> {
        let collection_proto_map = CodeStubAssembler::load_map(
            &raw mut (*this).base,
            TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                &raw mut (*this).base,
                CodeStubAssembler::load_map(
                    &raw mut (*this).base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            collection,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            )),
        );
        CodeStubAssembler::tagged_equal(
            &raw mut (*this).base,
            TNode::<UnionObject>::from_t_node_map(collection_proto_map),
            TNode::<UnionObject>::from_t_node_map(Self::get_initial_collection_prototype(
                this,
                variant,
                native_context,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_821_VALUE.p() }),
        )
    }

    /// Loads an element from a fixed array.  If the element is the hole, returns
    /// `undefined`.
    pub unsafe fn load_and_normalize_fixed_array_element(
        this: *mut Self,
        elements: TNode<FixedArray>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        let element = CodeStubAssembler::unsafe_load_fixed_array_element(&raw mut (*this).base, elements, index, 0);
        {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base,
                CodeStubAssembler::is_the_hole(
                    &raw mut (*this).base,
                    element,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_373_VALUE.p() }),
                ),
                {
                    function_2::<TNode<Object>>::construct::<
                        BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2,
                    >(
                        t.p(), BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2 { this_: this }
                    );
                    t.live()
                },
                {
                    function_2::<TNode<Object>>::construct::<
                        BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure,
                    >(
                        t_2.p(), BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure { element }
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2 {
    pub this_: *mut BaseCollectionsAssembler,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        CodeStubAssembler::undefined_constant(&raw mut (*(*this).this_).base)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure {
    pub element: TNode<Object>,
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { (*this).element }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<ReadOnly<Undefined>>, 0>
    for BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure_2::call(this)
    }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<Object>, 0> for BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        BaseCollectionsAssemblerLoadAndNormalizeFixedArrayElementClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl BaseCollectionsAssembler {
    /// Loads an element from a fixed double array.  If the element is the hole,
    /// returns `undefined`.
    pub unsafe fn load_and_normalize_fixed_double_array_element(
        this: *mut Self,
        elements: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            entry = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            if_hole_or_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let element = CodeStubAssembler::load_fixed_double_array_element(
            &raw mut (*this).base,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    elements,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            index,
            if_hole_or_undefined,
            if_hole_or_undefined,
            MachineType::Float64(),
        );
        // not hole
        TypedCodeAssemblerVariable::<Object>::assign(
            entry,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                &raw mut (*this).base,
                element,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(&raw mut (*this).base, if_hole_or_undefined);
        TypedCodeAssemblerVariable::<Object>::assign(
            entry,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(&raw mut (*this).base, next);
        TypedCodeAssemblerVariable::<Object>::value(entry)
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// a helper function to unwrap a fast js collection and load its length.
    /// var_entries_table is a variable meant to store the unwrapped collection.
    /// var_number_of_elements is a variable meant to store the length of the
    /// unwrapped collection. the function jumps to if_not_fast_collection if the
    /// collection is not a fast js collection.
    pub unsafe fn get_entries_if_fast_collection_or_iterable(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: *mut TypedCodeAssemblerVariable<HeapObject>,
        var_number_of_elements: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_not_fast_collection: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            if_fast_js_set = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::branch_if_iterable_with_original_value_set_iterator(
            this,
            initial_entries,
            context,
            if_fast_js_set,
            if_not_fast_collection,
        );
        bind_2!(this, if_fast_js_set);
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_entries_table,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(Self::set_or_set_iterator_to_set(this, initial_entries)),
        );
        let size_smi = CodeStubAssembler::load_object_field_smi(
            &raw mut (*this).base.base,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_entries_table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_number_of_elements,
            CodeStubAssembler::positive_smi_untag(&raw mut (*this).base.base, size_smi),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, exit);
        bind_2!(this, exit);
    }

    /// Adds constructor entries to a collection when constructing from a Set
    pub unsafe fn add_constructor_entries_from_set(
        this: *mut Self,
        collection: TNode<JSSet>,
        mut table: TNode<OrderedHashSet>,
    ) {
        let mut entry_table = CodeStubAssembler::load_object_field_ordered_hash_set(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_set(collection),
            BaseCollectionsAssembler::get_table_offset(
                this as *mut BaseCollectionsAssembler,
                BaseCollectionsAssemblerVariant::Set,
            ),
        );
        let number_of_buckets = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let number_of_elements = CodeStubAssembler::load_and_untag_positive_smi_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
        );
        let number_of_deleted_elements = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<
                        { OrderedHashSet::PREFIX_SIZE },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let used_capacity = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            number_of_elements,
            number_of_deleted_elements,
        );
        let loop_bound = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_mul(
                &raw mut (*this).base.base.base_code_assembler,
                used_capacity,
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE as isize,
                ),
            ),
            number_of_buckets,
        );
        let mut number_of_buckets_entry_table = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ordered_hash_set(entry_table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            entry_key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry_table_occupancy = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        let loop_vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[var_entry_table_occupancy as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base.base_code_assembler),
        );
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let set_entry = AddConstructorEntriesFromSetClosure {
            entry_key,
            this_: this,
            table: &raw mut table,
            entry_table: &raw mut entry_table,
            number_of_buckets_entry_table: &raw mut number_of_buckets_entry_table,
            var_entry_table_occupancy,
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection. The iteration is based on the layout of the ordered hash
        // table.
        {
            rt::temp!(t, function_91);
            function_91::construct::<AddConstructorEntriesFromSetClosure>(t.p(), set_entry);
            CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                IntPtrT,
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                &raw mut (*this).base.base,
                &raw const loop_vars,
                number_of_buckets,
                loop_bound,
                t.live(),
                OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, exit);
        bind_2!(this, exit);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddConstructorEntriesFromSetClosure {
    pub entry_key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub table: *mut TNode<OrderedHashSet>,
    pub entry_table: *mut TNode<OrderedHashSet>,
    pub number_of_buckets_entry_table: *mut TNode<IntPtrT>,
    pub var_entry_table_occupancy: *mut TypedCodeAssemblerVariable<IntPtrT>,
}

#[cfg(feature = "builtins")]
impl AddConstructorEntriesFromSetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            (*this).entry_key,
            CollectionsBuiltinsAssembler::unsafe_load_key_from_ordered_hash_table_entry::<OrderedHashSet, 1>(
                (*this).this_,
                *(*this).table,
                index,
            ),
        );
        rt::object!(
            if_key_is_not_hole = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            continue_loop = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_hash_table_hole(
                &raw mut (*(*this).this_).base.base,
                TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                    (*this).entry_key,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1788_VALUE.p() }),
            )),
            continue_loop,
            if_key_is_not_hole,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, if_key_is_not_hole);
        CollectionsBuiltinsAssembler::add_new_to_ordered_hash_set(
            (*this).this_,
            *(*this).entry_table,
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value((*this).entry_key),
            *(*this).number_of_buckets_entry_table,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_entry_table_occupancy),
        );
        CodeStubAssembler::increment::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            (*this).var_entry_table_occupancy,
            1,
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, continue_loop);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, continue_loop);
    }
}

#[cfg(feature = "builtins")]
impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for AddConstructorEntriesFromSetClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) { AddConstructorEntriesFromSetClosure::call(this, index) }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// a helper to load constructor entries from a fast js collection.
    pub unsafe fn add_constructor_entries_from_fast_collection(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        if matches!(variant, BaseCollectionsAssemblerVariant::Set) {
            Self::add_constructor_entries_from_set(
                this,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_set_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    collection,
                    rt::EMPTY.as_ptr(),
                )),
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_ordered_hash_set_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        source_table,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
        }
    }

    pub unsafe fn allocate_table(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        if matches!(variant, BaseCollectionsAssemblerVariant::Map) {
            TNode::<HeapObject>::from_t_node_ordered_hash_map(CodeStubAssembler::allocate_ordered_hash_map(
                &raw mut (*this).base.base,
            ))
        } else {
            let capacity =
                CodeStubAssembler::hash_table_compute_capacity(&raw mut (*this).base.base, at_least_space_for);
            TNode::<HeapObject>::from_t_node_ordered_hash_set(
                CodeStubAssembler::allocate_ordered_hash_set_with_capacity(&raw mut (*this).base.base, capacity),
            )
        }
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            767,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapConstructor);
        MapConstructorAssembler::generate_map_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapConstructorAssembler {
    pub unsafe fn generate_map_constructor_impl(this: *mut Self) {
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() }),
        );
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1108_VALUE.p() }),
        );
        BaseCollectionsAssembler::generate_constructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssemblerVariant::Map,
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::map_string::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_CONSTRUCTOR_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapConstructorAssembler) { MapConstructorAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapConstructorAssemblerVtable {
            destroy: MapConstructorAssembler::destroy,
            delete: |p0| unsafe {
                MapConstructorAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            777,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetConstructor);
        SetConstructorAssembler::generate_set_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetConstructorAssembler {
    pub unsafe fn generate_set_constructor_impl(this: *mut Self) {
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
        );
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1349_VALUE.p() }),
        );
        BaseCollectionsAssembler::generate_constructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssemblerVariant::Set,
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::set_string::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_CONSTRUCTOR_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetConstructorAssembler) { SetConstructorAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetConstructorAssemblerVtable {
            destroy: SetConstructorAssembler::destroy,
            delete: |p0| unsafe {
                SetConstructorAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn call_get_or_create_hash_raw(this: *mut Self, key: TNode<HeapObject>) -> TNode<Smi> {
        let function_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::get_or_create_hash_raw(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssemblerCheckedNode<Object, false>>::to_smi_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_c_function_node::<ExternalReference, HeapObject>(
                &raw mut (*this).base.base.base_code_assembler,
                function_addr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_tagged),
                make_pair::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                make_pair::<MachineType, TNode<HeapObject>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ));
        result
    }

    pub unsafe fn call_get_hash_raw(this: *mut Self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        let function_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::orderedhashmap_gethash_raw(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssemblerCheckedNode<Object, false>>::to_smi_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_c_function_node::<ExternalReference, HeapObject>(
                &raw mut (*this).base.base.base_code_assembler,
                function_addr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_tagged),
                make_pair::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                make_pair::<MachineType, TNode<HeapObject>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::positive_smi_to_uint32(&raw mut (*this).base.base, result)
    }

    pub unsafe fn get_hash(this: *mut Self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_hash = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            if_receiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(&raw mut (*this).base.base, key)),
            if_receiver,
            if_other,
            BranchHint::None,
        );
        bind_2!(this, if_receiver);
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_hash,
            CodeStubAssembler::load_js_receiver_identity_hash(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, if_other);
        TypedCodeAssemblerVariable::<Uint32T>::assign(var_hash, Self::call_get_hash_raw(this, key));
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<Uint32T>::value(var_hash)
    }

    pub unsafe fn same_value_zero_smi(
        this: *mut Self,
        key_smi: TNode<Smi>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        // If the key is the same, we are done.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(candidate_key),
                TNode::<UnionObject>::from_t_node_smi(key_smi),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_38_VALUE.p() }),
            )),
            if_same,
            GotoHint::None,
        );
        // If the candidate key is smi, then it must be different (because
        // we already checked for equality above).
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(candidate_key),
            )),
            if_not_same,
            GotoHint::None,
        );
        // If the candidate key is not smi, we still have to check if it is a
        // heap number with the same value.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                cast_4!(this, candidate_key),
            )),
            if_not_same,
            GotoHint::None,
        );
        let candidate_key_number =
            CodeStubAssembler::load_heap_number_value(&raw mut (*this).base.base, cast_4!(this, candidate_key));
        let key_number = CodeStubAssembler::smi_to_float64(&raw mut (*this).base.base, key_smi);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                candidate_key_number,
                key_number,
            )),
            if_same,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_not_same);
    }

    pub unsafe fn branch_if_map_iterator_protector_valid(
        this: *mut Self,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        let protector_cell = CodeStubAssembler::map_iterator_protector_constant(&raw mut (*this).base.base);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base_code_assembler,
                    Protectors::PROTECTOR_VALID,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1162_VALUE.p() }),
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
        this: *mut Self,
        iterator: TNode<Object>,
        context: TNode<Context>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            if_key_or_value_iterator = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            extra_checks = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if iterator is a keys or values JSMapIterator.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(iterator),
            )),
            if_false,
            GotoHint::None,
        );
        let iter_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, iterator));
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, iter_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            if_false,
            BranchHint::None,
        );
        bind_2!(this, if_key_or_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            cast_4!(this, iterator),
            offset_of!(JSCollectionIterator, index) as i32,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_723_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        Self::branch_if_map_iterator_protector_valid(this, extra_checks, if_false);
        bind_2!(this, extra_checks);
        // Check if the iterator object has the original %MapIteratorPrototype%.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let initial_map_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let map_iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            iter_map,
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(map_iter_proto),
                TNode::<UnionObject>::from_t_node_object(initial_map_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1234_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the original MapIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, map_iter_proto),
        ));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(iter_proto),
                TNode::<UnionObject>::from_t_node_object(initial_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1972_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn branch_if_iterable_with_original_key_or_value_map_iterator(
    state: *mut CodeAssemblerState,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: *mut CodeAssemblerLabel,
    if_false: *mut CodeAssemblerLabel,
) {
    rt::object!(assembler = CollectionsBuiltinsAssembler::construct(state));
    CollectionsBuiltinsAssembler::branch_if_iterable_with_original_key_or_value_map_iterator(
        assembler, iterable, context, if_true, if_false,
    );
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn branch_if_set_iterator_protector_valid(
        this: *mut Self,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        let protector_cell = CodeStubAssembler::set_iterator_protector_constant(&raw mut (*this).base.base);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_property_cell(protector_cell),
                    offset_of!(PropertyCell, value) as i32,
                )),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base_code_assembler,
                    Protectors::PROTECTOR_VALID,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_374_VALUE.p() }),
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
        this: *mut Self,
        iterable: TNode<Object>,
        context: TNode<Context>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            if_set = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_value_iterator = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_protector = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_result = TypedCodeAssemblerVariable::<BoolT>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(iterable),
            )),
            if_false,
            GotoHint::None,
        );
        let iterable_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, cast_4!(this, iterable));
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, iterable_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_SET_TYPE as i32,
            )),
            if_set,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_value_iterator,
            if_false,
            BranchHint::None,
        );
        bind_2!(this, if_set);
        // Check if the set object has the original Set prototype.
        let initial_set_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                &raw mut (*this).base.base,
                context,
            )),
            ContextField::INITIAL_SET_PROTOTYPE_INDEX as i32,
        );
        let set_proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            iterable_map,
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(set_proto),
                TNode::<UnionObject>::from_t_node_object(initial_set_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1514_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, check_protector);
        bind_2!(this, if_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            cast_4!(this, iterable),
            offset_of!(JSCollectionIterator, index) as i32,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base_code_assembler,
                    0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1332_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the iterator object has the original SetIterator prototype.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let initial_set_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let set_iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            iterable_map,
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(set_iter_proto),
                TNode::<UnionObject>::from_t_node_object(initial_set_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1328_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        // Check if the original SetIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_map(&raw mut (*this).base.base, set_iter_proto),
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(iter_proto),
                TNode::<UnionObject>::from_t_node_object(initial_iter_proto),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_722_VALUE.p() }),
            )),
            if_false,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, check_protector);
        bind_2!(this, check_protector);
        Self::branch_if_set_iterator_protector_valid(this, if_true, if_false);
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn branch_if_iterable_with_original_value_set_iterator(
    state: *mut CodeAssemblerState,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: *mut CodeAssemblerLabel,
    if_false: *mut CodeAssemblerLabel,
) {
    rt::object!(assembler = CollectionsBuiltinsAssembler::construct(state));
    CollectionsBuiltinsAssembler::branch_if_iterable_with_original_value_set_iterator(
        assembler, iterable, context, if_true, if_false,
    );
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// A helper function to help extract the {table} from either a Set or
    /// SetIterator. The function has a side effect of marking the
    /// SetIterator (if SetIterator is passed) as exhausted.
    pub unsafe fn set_or_set_iterator_to_set(this: *mut Self, iterable: TNode<Object>) -> TNode<OrderedHashSet> {
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashSet>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashSet>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_set = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_iterator = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let instance_type = CodeStubAssembler::load_instance_type(&raw mut (*this).base.base, cast_4!(this, iterable));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_SET_TYPE as i32,
            )),
            if_set,
            if_iterator,
            BranchHint::None,
        );
        bind_2!(this, if_set);
        // {iterable} is a JSSet.
        TypedCodeAssemblerVariable::<OrderedHashSet>::assign(
            var_table,
            CodeStubAssembler::load_object_field_ordered_hash_set(
                &raw mut (*this).base.base,
                cast_4!(this, iterable),
                BaseCollectionsAssembler::get_table_offset(
                    this as *mut BaseCollectionsAssembler,
                    BaseCollectionsAssemblerVariant::Set,
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, if_iterator);
        // {iterable} is a JSSetIterator.
        // Transition the {iterable} table if necessary.
        let iterator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_set_iterator_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                iterable,
                rt::EMPTY.as_ptr(),
            ));
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = Self::transition_and_update_js_set_iterator(this, iterator);
        TupleIntPtrTTNodeRefOrderedHashSet::assign_pair(
            &mut tie::<*mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
            &raw mut t,
        );
        TypedCodeAssemblerVariable::<OrderedHashSet>::assign(var_table, table);
        // Set the {iterable} to exhausted if it's an iterator.
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashSet,
        );
        let number_of_elements = CodeStubAssembler::load_and_untag_positive_smi_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
            offset_of!(JSCollectionIterator, index) as i32,
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, number_of_elements),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table)
    }

    /// Create a JSArray with PACKED_ELEMENTS kind from a Map.prototype.keys() or
    /// Map.prototype.values() iterator. The iterator is assumed to satisfy
    /// IterableWithOriginalKeyOrValueMapIterator. This function will skip the
    /// iterator and iterate directly on the underlying hash table. In the end it
    /// will update the state of the iterator to 'exhausted'.
    pub unsafe fn map_iterator_to_list(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<JSMapIterator>,
    ) -> TNode<JSArray> {
        // Transition the {iterator} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = Self::transition_and_update_js_map_iterator(this, iterator);
        TupleIntPtrTTNodeRefOrderedHashMap::assign_pair(
            &mut tie::<*mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
            &raw mut t,
        );
        let size_smi = CodeStubAssembler::load_object_field_smi(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        let size = CodeStubAssembler::positive_smi_untag(&raw mut (*this).base.base, size_smi);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            kind,
            CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context),
        );
        let array = CodeStubAssembler::allocate_js_array_int_ptr_t(
            &raw mut (*this).base.base,
            kind,
            array_map,
            size,
            size_smi,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let elements =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_elements(
                    &raw mut (*this).base.base,
                    TNode::<JSObject>::from_t_node_js_array(array),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let first_element_offset: i32 = 7;
        let first_to_element_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*this).base.base,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            kind,
            0,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base.base_code_assembler,
                    first_to_element_offset,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        first_element_offset as isize
                    )
                ),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(index, &raw mut (*this).base.base.base_code_assembler)
        );
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[var_index as *mut CodeAssemblerVariable, var_offset as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size: 2,
            },
            CodeAssembler::zone(&raw const (*this).base.base.base_code_assembler),
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_index as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                &raw mut (*this).base.base.base_code_assembler,
                &raw const vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            continue_loop = CodeAssemblerLabel::construct_with_merged_variables(
                &raw mut (*this).base.base.base_code_assembler,
                &raw const vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_key = CodeAssemblerLabel::construct_with_merged_variables(
                &raw mut (*this).base.base.base_code_assembler,
                &raw const vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_value = CodeAssemblerLabel::construct_with_merged_variables(
                &raw mut (*this).base.base.base_code_assembler,
                &raw const vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::next_skip_hash_table_holes::<
            OrderedHashMap,
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
        >(this, table, TypedCodeAssemblerVariable::<IntPtrT>::value(var_index), done);
        TupleIntPtrTTNodeRefObject::assign_js_any(
            &mut tie_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut entry_key,
                &raw mut entry_start_position,
                &raw mut cur_index,
            ),
            &raw mut t_2,
        );
        // Decide to write key or value.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
                )),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            write_key,
            write_value,
            BranchHint::None,
        );
        bind_2!(this, write_key);
        CodeAssembler::store_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            elements.to_node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
            entry_key.to_node_ptr(),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_loop);
        bind_2!(this, write_value);
        let entry_value = TNode::<Object>::from_t_node_smi_union_object_2(
            Self::unsafe_load_value_from_ordered_hash_map_entry(this, table, entry_start_position),
        );
        CodeAssembler::store_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            elements.to_node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
            entry_value.to_node_ptr(),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, continue_loop);
        bind_2!(this, continue_loop);
        // Increment the array offset and continue the loop to the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::assign(var_index, cur_index);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, TAGGED_SIZE as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, done);
        // Set the {iterator} to exhausted.
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashMap,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
            offset_of!(JSCollectionIterator, index) as i32,
            CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            ),
        );
        CodeAssembler::unchecked_cast_t_node::<JSArray, JSArray>(&raw mut (*this).base.base.base_code_assembler, array)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapIteratorToList(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapIteratorToListAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapIteratorToList".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1120,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapIteratorToList);
        MapIteratorToListAssembler::generate_map_iterator_to_list_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapIteratorToListAssembler {
    pub unsafe fn generate_map_iterator_to_list_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_60::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_281_VALUE.p() }),
        );
        let iterator = Self::parameter::<JSMapIterator>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_60::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1520_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(CollectionsBuiltinsAssembler::map_iterator_to_list(
                this as *mut CollectionsBuiltinsAssembler,
                context,
                iterator,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_ITERATOR_TO_LIST_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_60,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapIteratorToListAssembler) { MapIteratorToListAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_ITERATOR_TO_LIST_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapIteratorToListAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapIteratorToListAssemblerVtable {
            destroy: MapIteratorToListAssembler::destroy,
            delete: |p0| unsafe {
                MapIteratorToListAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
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
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<HeapObject>,
    ) -> TNode<JSArray> {
        let table = Self::set_or_set_iterator_to_set(this, TNode::<Object>::from_t_node_heap_object(iterable));
        let size_smi = CodeStubAssembler::load_object_field_smi(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
        );
        let size = CodeStubAssembler::positive_smi_untag(&raw mut (*this).base.base, size_smi);
        let kind = ElementsKind::PACKED_ELEMENTS;
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            kind,
            CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context),
        );
        let array = CodeStubAssembler::allocate_js_array_int_ptr_t(
            &raw mut (*this).base.base,
            kind,
            array_map,
            size,
            size_smi,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let elements =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_elements(
                    &raw mut (*this).base.base,
                    TNode::<JSObject>::from_t_node_js_array(array),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let first_element_offset: i32 = 7;
        let first_to_element_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*this).base.base,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            kind,
            0,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base.base_code_assembler,
                    first_to_element_offset,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        first_element_offset as isize
                    )
                ),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_index as *mut CodeAssemblerVariable, var_offset as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t = Self::next_skip_hash_table_holes::<
            OrderedHashSet,
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
        >(this, table, TypedCodeAssemblerVariable::<IntPtrT>::value(var_index), done);
        TupleIntPtrTTNodeRefObject::assign_js_any(
            &mut tie_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut entry_key,
                &raw mut entry_start_position,
                &raw mut cur_index,
            ),
            &raw mut t,
        );
        CodeAssembler::store_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            elements.to_node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
            entry_key.to_node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(var_index, cur_index);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_offset,
            CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, TAGGED_SIZE as isize),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, done);
        CodeAssembler::unchecked_cast_t_node::<JSArray, JSArray>(&raw mut (*this).base.base.base_code_assembler, array)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetOrSetIteratorToList(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetOrSetIteratorToListAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetOrSetIteratorToList".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1171,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetOrSetIteratorToList);
        SetOrSetIteratorToListAssembler::generate_set_or_set_iterator_to_list_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrSetIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetOrSetIteratorToListAssembler {
    pub unsafe fn generate_set_or_set_iterator_to_list_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_62::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1769_VALUE.p() }),
        );
        let object = Self::parameter::<HeapObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_62::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(CollectionsBuiltinsAssembler::set_or_set_iterator_to_list(
                this as *mut CollectionsBuiltinsAssembler,
                context,
                object,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_62,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_OR_SET_ITERATOR_TO_LIST_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetOrSetIteratorToListAssembler) { SetOrSetIteratorToListAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_OR_SET_ITERATOR_TO_LIST_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<SetOrSetIteratorToListAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetOrSetIteratorToListAssemblerVtable {
        destroy: SetOrSetIteratorToListAssembler::destroy,
        delete: |p0| unsafe {
            SetOrSetIteratorToListAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn compute_unseeded_hash(this: *mut Self, key: TNode<IntPtrT>) -> TNode<Word32T> {
        // Must match v8::base::hash32 followed by the SMI_HASH_MASK mask (i.e. the
        // body of smi_hash32 in utils.h). We use rapidhash "mum" on 64-bit targets;
        // on 32-bit targets the Turboshaft ia32 backend has no 64-bit integer
        // instruction selection, so we keep Wang's 32-bit mixer.

        let k = CodeAssembler::change_uint32_to_uint64(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::truncate_int_ptr_to_int32(
                &raw mut (*this).base.base,
                key,
            )),
        );
        let a = CodeAssembler::word64_xor(
            &raw mut (*this).base.base.base_code_assembler,
            k,
            CodeAssembler::uint64_constant(&raw mut (*this).base.base.base_code_assembler, RAPIDHASH_SECRET1),
        );
        let b = CodeAssembler::word64_xor(
            &raw mut (*this).base.base.base_code_assembler,
            k,
            CodeAssembler::uint64_constant(&raw mut (*this).base.base.base_code_assembler, RAPIDHASH_SECRET2),
        );
        let lo = CodeAssembler::uint64_mul(&raw mut (*this).base.base.base_code_assembler, a, b);
        let hi = CodeAssembler::uint64_mul_high(&raw mut (*this).base.base.base_code_assembler, a, b);
        let hash = CodeStubAssembler::truncate_word64_to_word32(
            &raw mut (*this).base.base,
            TNode::<Word64T>::from_t_node_uint64_t(CodeAssembler::word64_xor(
                &raw mut (*this).base.base.base_code_assembler,
                lo,
                hi,
            )),
        );
        CodeAssembler::word32_and_word32_t_word32_t(
            &raw mut (*this).base.base.base_code_assembler,
            hash,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                SMI_HASH_MASK as i32,
            )),
        )
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForSmiKeyClosure<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub smi_key: *mut TNode<Smi>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForSmiKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::same_value_zero_smi(
            (*this).this_,
            *(*this).smi_key,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

pub trait Call<T, U, V>: Sized {
    unsafe fn call(this: *const Self, out: T, idx: U, element: V);
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> Call<TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>
    for FindOrderedHashTableEntryForSmiKeyClosure<CollectionType>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        FindOrderedHashTableEntryForSmiKeyClosure::<CollectionType>::call(this, other_key, if_same, if_not_same)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForStringKeyClosure<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_tagged: *mut TNode<String>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForStringKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) where
        CollectionType: CallValue,
    {
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*(*this).this_).base.base,
                TNode::<UnionObject>::from_t_node_string(*(*this).key_tagged),
                TNode::<UnionObject>::from_t_node_object(other_key),
                SourceLocation::current(source_location { __ptr: <CollectionType as CallValue>::value().p() }),
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> Call<TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>
    for FindOrderedHashTableEntryForStringKeyClosure<CollectionType>
where
    CollectionType: CallValue,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        FindOrderedHashTableEntryForStringKeyClosure::<CollectionType>::call(this, other_key, if_same, if_not_same)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_float: *const TNode<Float64T>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::same_value_zero_heap_number(
            (*this).this_,
            *(*this).key_float,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> Call<TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>
    for FindOrderedHashTableEntryForHeapNumberKeyClosure<CollectionType>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        FindOrderedHashTableEntryForHeapNumberKeyClosure::<CollectionType>::call(this, other_key, if_same, if_not_same)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_big_int: *mut TNode<BigInt>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::same_value_zero_bigint(
            (*this).this_,
            *(*this).key_big_int,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> Call<TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>
    for FindOrderedHashTableEntryForBigIntKeyClosure<CollectionType>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        FindOrderedHashTableEntryForBigIntKeyClosure::<CollectionType>::call(this, other_key, if_same, if_not_same)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashTableEntryForOtherKeyClosure<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_heap_object: *mut TNode<HeapObject>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> FindOrderedHashTableEntryForOtherKeyClosure<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) where
        CollectionType: CallValue_3,
    {
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*(*this).this_).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(*(*this).key_heap_object),
                TNode::<UnionObject>::from_t_node_object(other_key),
                SourceLocation::current(source_location { __ptr: <CollectionType as CallValue_3>::value().p() }),
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl<CollectionType: Copy> Call<TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel>
    for FindOrderedHashTableEntryForOtherKeyClosure<CollectionType>
where
    CollectionType: CallValue_3,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        FindOrderedHashTableEntryForOtherKeyClosure::<CollectionType>::call(this, other_key, if_same, if_not_same)
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Specialization for bigints.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn same_value_zero_bigint(
        this: *mut Self,
        key: TNode<BigInt>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(candidate_key),
            )),
            if_not_same,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint(
                &raw mut (*this).base.base,
                cast_4!(this, candidate_key),
            )),
            if_not_same,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_object(CodeAssembler::call_runtime_function_id_2::<BigInt, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::BigIntEqualToBigInt,
                    TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                        &raw mut (*this).base.base,
                    )),
                    key,
                    candidate_key,
                )),
                TNode::<UnionObject>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_440_VALUE.p() }),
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
        this: *mut Self,
        key_float: TNode<Float64T>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            if_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_keyisnan = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(candidate_key),
            )),
            if_smi,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                cast_4!(this, candidate_key),
            )),
            if_not_same,
            GotoHint::None,
        );
        // {candidate_key} is a heap number.
        let candidate_float =
            CodeStubAssembler::load_heap_number_value(&raw mut (*this).base.base, cast_4!(this, candidate_key));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                key_float,
                candidate_float,
            )),
            if_same,
            GotoHint::None,
        );
        // same_value_zero needs to treat NaNs as equal. First check if {key_float}
        // is NaN.
        CodeStubAssembler::branch_if_float64_is_nan(&raw mut (*this).base.base, key_float, if_keyisnan, if_not_same);
        bind_2!(this, if_keyisnan);
        // Return true iff {candidate_key} is NaN.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                candidate_float,
                candidate_float,
            )),
            if_not_same,
            if_same,
            BranchHint::None,
        );
        bind_2!(this, if_smi);
        let candidate_float = CodeStubAssembler::smi_to_float64(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                candidate_key,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                key_float,
                candidate_float,
            )),
            if_same,
            if_not_same,
            BranchHint::None,
        );
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn OrderedHashTableHealIndex(state: *mut CodeAssemblerState) {
        rt::object!(assembler = OrderedHashTableHealIndexAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"OrderedHashTableHealIndex".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1321,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base,
            builtin::OrderedHashTableHealIndex,
        );
        OrderedHashTableHealIndexAssembler::generate_ordered_hash_table_heal_index_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHealIndexAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl OrderedHashTableHealIndexAssembler {
    pub unsafe fn generate_ordered_hash_table_heal_index_impl(this: *mut Self) {
        let table = Self::parameter::<HeapObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_50::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1128_VALUE.p() }),
        );
        let index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_50::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1104_VALUE.p() }),
        );
        rt::object!(
            return_index = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_zero = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if we need to update the {index}.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                &raw mut (*this).base.base.base,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 0),
                index,
            )),
            return_zero,
            GotoHint::None,
        );
        // Check if the {table} was cleared.
        let number_of_deleted_elements = CodeStubAssembler::load_and_untag_to_word32_object_field(
            &raw mut (*this).base.base.base,
            table,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<{ OrderedHashMap::PREFIX_SIZE }>(
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(number_of_deleted_elements),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CLEARED_TABLE_SENTINEL,
                )),
            )),
            return_zero,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_i = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_index = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(index, &raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_i as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, loop_);
        let i = TypedCodeAssemblerVariable::<Int32T>::value(var_i);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(i),
                TNode::<Word32T>::from_t_node_int32_t(number_of_deleted_elements),
            )),
            return_index,
            GotoHint::None,
        );
        let removed_index =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element_t_node_uint_ptr_t(
                    &raw mut (*this).base.base.base,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_fixed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base.base.base_code_assembler,
                            table,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    CodeAssembler::change_uint32_to_word(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(i),
                    ),
                    OrderedHashTable::<OrderedHashMap, 2>::removed_holes_index().wrapping_mul(TAGGED_SIZE),
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_greater_than_or_equal(
                &raw mut (*this).base.base.base,
                removed_index,
                index,
            )),
            return_index,
            GotoHint::None,
        );
        CodeStubAssembler::decrement(&raw mut (*this).base.base.base, var_index, 1);
        TypedCodeAssemblerVariable::<Int32T>::assign(
            var_i,
            CodeAssembler::int32_add(
                &raw mut (*this).base.base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_i),
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base.base_code_assembler, 1),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, return_index);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(TypedCodeAssemblerVariable::<Smi>::value(var_index)),
        );
        bind_3!(this, return_zero);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                0,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const ORDERED_HASH_TABLE_HEAL_INDEX_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_50,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
        OrderedHashTableHealIndexAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
pub static ORDERED_HASH_TABLE_HEAL_INDEX_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableHealIndexAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableHealIndexAssemblerVtable {
        destroy: OrderedHashTableHealIndexAssembler::destroy,
        delete: |p0| unsafe {
            OrderedHashTableHealIndexAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionAndUpdateClosure<IteratorType, TableType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub iterator: TNode<IteratorType>,
    pub _of: std::marker::PhantomData<(IteratorType, TableType)>,
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>> for TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap> {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, index: TNode<IntPtrT>) {
        TransitionAndUpdateClosure::<JSMapIterator, OrderedHashMap>::call(this, table, index)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashSet>, TNode<IntPtrT>> for TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet> {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, index: TNode<IntPtrT>) {
        TransitionAndUpdateClosure::<JSSetIterator, OrderedHashSet>::call(this, table, index)
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn transition_ordered_hash_set_no_update(
        this: *mut Self,
        table_arg: TNode<OrderedHashSet>,
        index_arg: TNode<IntPtrT>,
    ) -> TorqueStructOrderedHashSetIndexPair {
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        {
            rt::temp!(t, function_99);
            function_99::construct::<TransitionOrderedHashSetNoUpdateClosure>(
                t.p(),
                TransitionOrderedHashSetNoUpdateClosure { _empty: 0 },
            );
            let mut t_2 = Self::transition_ordered_hash_set(this, table_arg, index_arg, t.live());
            TupleIntPtrTTNodeRefOrderedHashSet::assign_pair(
                &mut tie::<*mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
                &raw mut t_2,
            );
        }
        TorqueStructOrderedHashSetIndexPair { table, index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionOrderedHashSetNoUpdateClosure {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn next_key_value_index_tuple_unmodified_table(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = Self::next_skip_hash_table_holes_int32_t::<
            OrderedHashMap,
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            2,
        >(this, table, number_of_buckets, used_capacity, index, if_end);
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut key,
                &raw mut entry_start_position,
                &raw mut next_index,
            ),
            &raw mut t,
        );
        let value = <CodeAssemblerCheckedNode<UnionHeapNumberArrayList, true>>::to_js_any_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberArrayList>(
                &raw mut (*this).base.base.base_code_assembler,
                Self::unsafe_load_value_from_ordered_hash_map_entry(this, table, entry_start_position),
                rt::EMPTY.as_ptr(),
            ),
        );
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn next_key_value_index_tuple(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t = Self::next_skip_hash_table_holes::<
            OrderedHashMap,
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
        >(this, table, index, if_end);
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut key,
                &raw mut entry_start_position,
                &raw mut next_index,
            ),
            &raw mut t,
        );
        let value = <CodeAssemblerCheckedNode<UnionHeapNumberArrayList, true>>::to_js_any_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberArrayList>(
                &raw mut (*this).base.base.base_code_assembler,
                Self::unsafe_load_value_from_ordered_hash_map_entry(this, table, entry_start_position),
                rt::EMPTY.as_ptr(),
            ),
        );
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn load_table(this: *mut Self, receiver: TNode<JSMap>) -> TNode<OrderedHashMap> {
        CodeStubAssembler::load_object_field_ordered_hash_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_map(receiver),
            offset_of!(JSMap, base.table) as i32,
        )
    }

    pub unsafe fn table_get_if_exists(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        if_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<UnionHeapNumberBigInt> {
        let index = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin::<OrderedHashMap, Object, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::FindOrderedHashMapEntry,
                TNode::<Object>::from_t_node_context(context),
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::object!(
            if_found_internal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_greater_than_or_equal(
                &raw mut (*this).base.base,
                index,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
            )),
            if_found_internal,
            if_not_found,
            BranchHint::None,
        );
        bind_2!(this, if_found_internal);
        let res = <CodeAssemblerCheckedNode<UnionHeapNumberArrayList, true>>::to_js_any_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberArrayList>(
                &raw mut (*this).base.base.base_code_assembler,
                Self::load_value_from_ordered_hash_map_entry(
                    this,
                    table,
                    CodeStubAssembler::smi_untag(&raw mut (*this).base.base, index),
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_found);
        res
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGet(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeGetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeGet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1608,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGet);
        MapPrototypeGetAssembler::generate_map_prototype_get_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetAssembler {
    pub unsafe fn generate_map_prototype_get_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1047_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1802_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1299_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.get".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let res = TNode::<Object>::from_t_node_js_any(CollectionsBuiltinsAssembler::table_get_if_exists(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver),
            TNode::<Object>::from_t_node_js_any(key),
            if_found,
            if_not_found,
        ));
        bind_3!(this, if_found);
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, res);
        bind_3!(this, if_not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_24,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeGetAssembler) { MapPrototypeGetAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeGetAssemblerVtable {
            destroy: MapPrototypeGetAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeGetAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeHas(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeHasAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1628,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeHas);
        MapPrototypeHasAssembler::generate_map_prototype_has_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeHasAssembler {
    pub unsafe fn generate_map_prototype_has_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_138_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1567_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_544_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.has".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let table = CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CollectionsBuiltinsAssembler::table_has_key(
                this as *mut CollectionsBuiltinsAssembler,
                TNode::<Object>::from_t_node_context(context),
                table,
                key,
            )),
            if_found,
            if_not_found,
            BranchHint::None,
        );
        bind_3!(this, if_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, if_not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_25,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeHasAssembler) { MapPrototypeHasAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeHasAssemblerVtable {
            destroy: MapPrototypeHasAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeHasAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn table_has_key(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashMap>,
        key: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<BoolT> {
        let index = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin::<OrderedHashMap, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::FindOrderedHashMapEntry,
                context,
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::smi_greater_than_or_equal(
            &raw mut (*this).base.base,
            index,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        )
    }

    /// Normalizes -0 to +0.
    pub unsafe fn normalize_number_key(
        this: *mut Self,
        key: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<UnionHeapNumberBigInt> {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            result = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(key, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(key),
            )),
            done,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base_code_assembler,
                        key,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            done,
            GotoHint::None,
        );
        let number = CodeStubAssembler::load_heap_number_value(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    key,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::float64_equal(
                &raw mut (*this).base.base.base_code_assembler,
                number,
                CodeAssembler::float64_constant(&raw mut (*this).base.base.base_code_assembler, 0.0),
            )),
            done,
            GotoHint::None,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            result,
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                0,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(result)
    }

    pub unsafe fn table_set(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        mut key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
        value: TNode<UnionHeapNumberBigInt>,
    ) {
        rt::object!(
            function_2<TNode<OrderedHashMap>>,
            grow = function_2::<TNode<OrderedHashMap>>::construct::<CollectionsBuiltinsAssemblerTableSetClosure>(
                CollectionsBuiltinsAssemblerTableSetClosure { this_: this, context, receiver }
            )
        );
        rt::object!(
            function_98,
            store_at_new_entry = function_98::construct::<CollectionsBuiltinsAssemblerTableSetClosure_2>(
                CollectionsBuiltinsAssemblerTableSetClosure_2 { this_: this, key: &raw mut key, value }
            )
        );
        rt::object!(
            function_98,
            store_at_existing_entry = function_98::construct::<CollectionsBuiltinsAssemblerTableSetClosure_3>(
                CollectionsBuiltinsAssemblerTableSetClosure_3 { this_: this, value }
            )
        );
        Self::add_to_ordered_hash_table::<
            OrderedHashMap,
            { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        >(this, table, key, grow, store_at_new_entry, store_at_existing_entry);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerTableSetClosure {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<JSMap>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerTableSetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CodeAssembler::call_runtime_object_function_id::<JSMap, Object>(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            FunctionId::MapGrow,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).receiver,
        );
        CollectionsBuiltinsAssembler::load_table((*this).this_, (*this).receiver)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerTableSetClosure_2 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
    pub value: TNode<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerTableSetClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_key_value_in_ordered_hash_map_entry(
            (*this).this_,
            tbl,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                *(*this).key,
            )),
            TNode::<Object>::from_t_node_js_any((*this).value),
            entry_start,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerTableSetClosure_3 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub value: TNode<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerTableSetClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_value_in_ordered_hash_map_entry(
            (*this).this_,
            tbl,
            TNode::<Object>::from_t_node_js_any((*this).value),
            entry_start,
        );
    }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<OrderedHashMap>, 0> for CollectionsBuiltinsAssemblerTableSetClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CollectionsBuiltinsAssemblerTableSetClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>> for CollectionsBuiltinsAssemblerTableSetClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssemblerTableSetClosure_2::call(this, tbl, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>> for CollectionsBuiltinsAssemblerTableSetClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssemblerTableSetClosure_3::call(this, tbl, entry_start)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeSet(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeSetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1786,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeSet);
        MapPrototypeSetAssembler::generate_map_prototype_set_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeSetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeSetAssembler {
    pub unsafe fn generate_map_prototype_set_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1370_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_803_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_461_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.set".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        CollectionsBuiltinsAssembler::table_set(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            value,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_map(receiver),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_12,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeSetAssembler) { MapPrototypeSetAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeSetAssemblerVtable {
            destroy: MapPrototypeSetAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeSetAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeGetOrInsertAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeGetOrInsert".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1802,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGetOrInsert);
        MapPrototypeGetOrInsertAssembler::generate_map_prototype_get_or_insert_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssembler {
    pub unsafe fn generate_map_prototype_get_or_insert_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_701_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_386_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_594_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1437_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsert".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            res = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(&raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            function_2<TNode<OrderedHashMap>>,
            grow = function_2::<TNode<OrderedHashMap>>::construct::<
                MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure,
            >(MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure {
                this_: this,
                context,
                receiver
            })
        );
        rt::object!(
            function_98,
            store_at_new_entry =
                function_98::construct::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2>(
                    MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2 {
                        this_: this,
                        key,
                        value,
                        res
                    }
                )
        );
        rt::object!(
            function_98,
            load_at_existing_entry =
                function_98::construct::<MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3>(
                    MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3 {
                        this_: this,
                        value,
                        res
                    }
                )
        );
        CollectionsBuiltinsAssembler::add_to_ordered_hash_table::<
            OrderedHashMap,
            { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        >(
            this as *mut CollectionsBuiltinsAssembler,
            CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            grow,
            store_at_new_entry,
            load_at_existing_entry,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(res)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<JSMap>,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CodeAssembler::call_runtime_object_function_id::<JSMap, Object>(
            &raw mut (*(*this).this_).base.base.base.base_code_assembler,
            FunctionId::MapGrow,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).receiver,
        );
        CollectionsBuiltinsAssembler::load_table((*this).this_ as *mut CollectionsBuiltinsAssembler, (*this).receiver)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2 {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
    pub value: TNode<UnionHeapNumberBigInt>,
    pub res: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_key_value_in_ordered_hash_map_entry(
            (*this).this_ as *mut CollectionsBuiltinsAssembler,
            tbl,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                (*this).key,
            )),
            TNode::<Object>::from_t_node_js_any((*this).value),
            entry_start,
        );
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign((*this).res, (*this).value);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3 {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub value: TNode<UnionHeapNumberBigInt>,
    pub res: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            (*this).res,
            <CodeAssemblerCheckedNode<UnionHeapNumberArrayList, true>>::to_js_any_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberArrayList>(
                    &raw mut (*(*this).this_).base.base.base.base_code_assembler,
                    CollectionsBuiltinsAssembler::load_value_from_ordered_hash_map_entry(
                        (*this).this_ as *mut CollectionsBuiltinsAssembler,
                        tbl,
                        entry_start,
                        CheckBounds::Always,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
    }
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_11,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeGetOrInsertAssembler) { MapPrototypeGetOrInsertAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapPrototypeGetOrInsertAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MapPrototypeGetOrInsertAssemblerVtable {
        destroy: MapPrototypeGetOrInsertAssembler::destroy,
        delete: |p0| unsafe {
            MapPrototypeGetOrInsertAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<OrderedHashMap>, 0>
    for MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>>
    for MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_2::call(this, tbl, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>>
    for MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        MapPrototypeGetOrInsertAssemblerGenerateMapPrototypeGetOrInsertImplClosure_3::call(this, tbl, entry_start)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeGetOrInsertComputedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeGetOrInsertComputed".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1840,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base,
            builtin::MapPrototypeGetOrInsertComputed,
        );
        MapPrototypeGetOrInsertComputedAssembler::generate_map_prototype_get_or_insert_computed_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertComputedAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn generate_map_prototype_get_or_insert_computed_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_489_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_475_VALUE.p() }),
        );
        let callback = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Callbackfn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_189_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1659_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsertComputed".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::throw_if_not_callable(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(callback),
            c"Map.prototype.getOrInsertComputed".as_ptr(),
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let res = TNode::<Object>::from_t_node_js_any(CollectionsBuiltinsAssembler::table_get_if_exists(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver),
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key)),
            if_found,
            if_not_found,
        ));
        bind_3!(this, if_found);
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, res);
        bind_3!(this, if_not_found);
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            key,
            CollectionsBuiltinsAssembler::normalize_number_key(
                this as *mut CollectionsBuiltinsAssembler,
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
            ),
        );
        let value = CodeStubAssembler::call_js_any_js_any::<UnionHeapNumberBigInt, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base.base,
            context,
            callback,
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(key),
        );
        // NOTE: The Map may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        CollectionsBuiltinsAssembler::table_set(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::load_table(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            value,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(value),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_10,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
        MapPrototypeGetOrInsertComputedAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapPrototypeGetOrInsertComputedAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MapPrototypeGetOrInsertComputedAssemblerVtable {
        destroy: MapPrototypeGetOrInsertComputedAssembler::destroy,
        delete: |p0| unsafe {
            MapPrototypeGetOrInsertComputedAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Store payload (key, value, or both) in {table} at {entry}. Does not connect
    /// the bucket chain and update the bucket head.
    pub unsafe fn store_value_in_ordered_hash_map_entry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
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
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
            entry_start,
            key,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            TAGGED_SIZE.wrapping_mul(OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index()),
            check_bounds,
        );
        Self::store_value_in_ordered_hash_map_entry(this, table, value, entry_start, check_bounds);
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MapPrototypeDeleteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1987,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeDelete);
        MapPrototypeDeleteAssembler::generate_map_prototype_delete_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeDeleteAssembler {
    pub unsafe fn generate_map_prototype_delete_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_367_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1011_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1394_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.delete".as_ptr(),
        );
        let table = CodeStubAssembler::load_object_field_ordered_hash_map(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table) as i32,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            entry_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CollectionsBuiltinsAssembler::try_lookup_ordered_hash_table_index::<
            OrderedHashMap,
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        >(
            this as *mut CollectionsBuiltinsAssembler, table, key, entry_start_position_or_hash, entry_found, not_found
        );
        bind_3!(this, not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, entry_found);
        // If we found the entry, mark the entry as deleted.
        CollectionsBuiltinsAssembler::store_key_value_in_ordered_hash_map_entry(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            TNode::<Object>::from_t_node_hash_table_hole(CodeStubAssembler::hash_table_hole_constant(
                &raw mut (*this).base.base.base,
            )),
            TNode::<Object>::from_t_node_hash_table_hole(CodeStubAssembler::hash_table_hole_constant(
                &raw mut (*this).base.base.base,
            )),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            CheckBounds::Always,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = CodeStubAssembler::smi_sub(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
            number_of_elements,
        );
        let number_of_deleted = CodeStubAssembler::smi_add(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<
                        { OrderedHashMap::PREFIX_SIZE },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements_offset::<{ OrderedHashMap::PREFIX_SIZE }>(
            ),
            number_of_deleted,
        );
        let number_of_buckets =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element(
                    &raw mut (*this).base.base.base,
                    TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
                    OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets_index::<{ OrderedHashMap::PREFIX_SIZE }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // If there fewer elements than #buckets / 2, shrink the table.
        rt::object!(
            shrink = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                &raw mut (*this).base.base.base,
                CodeStubAssembler::smi_add(&raw mut (*this).base.base.base, number_of_elements, number_of_elements),
                number_of_buckets,
            )),
            shrink,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, shrink);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            FunctionId::MapShrink,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_DELETE_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_23,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeDeleteAssembler) { MapPrototypeDeleteAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeDeleteAssemblerVtable {
            destroy: MapPrototypeDeleteAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeDeleteAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeAdd(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetPrototypeAddAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeAdd".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2044,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeAdd);
        SetPrototypeAddAssembler::generate_set_prototype_add_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeAddAssembler {
    pub unsafe fn generate_set_prototype_add_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1266_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_834_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_886_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.add".as_ptr(),
        );
        rt::object!(
            function_2<TNode<OrderedHashSet>>,
            grow = function_2::<TNode<OrderedHashSet>>::construct::<
                SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure,
            >(SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure {
                this_: this,
                context,
                receiver
            })
        );
        rt::object!(
            function_99,
            store_at_new_entry = function_99::construct::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2>(
                SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2 { this_: this, key }
            )
        );
        rt::object!(
            function_99,
            store_at_existing_entry =
                function_99::construct::<SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3>(
                    SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3 { _empty: 0 }
                )
        );
        let table = CodeStubAssembler::load_object_field_ordered_hash_set(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table) as i32,
        );
        CollectionsBuiltinsAssembler::add_to_ordered_hash_table::<
            OrderedHashSet,
            { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        >(
            this as *mut CollectionsBuiltinsAssembler, table, key, grow, store_at_new_entry, store_at_existing_entry
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, receiver);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure {
    pub this_: *mut SetPrototypeAddAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<Object>,
}

#[cfg(feature = "builtins")]
impl SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*(*this).this_).base.base.base.base_code_assembler,
            FunctionId::SetGrow,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).receiver,
        );
        CodeStubAssembler::load_object_field_ordered_hash_set(
            &raw mut (*(*this).this_).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base.base.base_code_assembler,
                (*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table) as i32,
        )
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2 {
    pub this_: *mut SetPrototypeAddAssembler,
    pub key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_key_in_ordered_hash_set_entry(
            (*this).this_ as *mut CollectionsBuiltinsAssembler,
            table,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                (*this).key,
            )),
            entry_start,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_3 {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
impl SetPrototypeAddAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_29,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeAddAssembler) { SetPrototypeAddAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeAddAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeAddAssemblerVtable {
            destroy: SetPrototypeAddAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeAddAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<OrderedHashSet>, 0> for SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashSet>, TNode<IntPtrT>>
    for SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        SetPrototypeAddAssemblerGenerateSetPrototypeAddImplClosure_2::call(this, table, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Adds an element to a set if the element is not already in the set.
    pub unsafe fn add_to_set_table(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<UnionHeapNumberBigInt>,
        method_name: TNode<String>,
    ) -> TNode<OrderedHashSet> {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            function_2<TNode<OrderedHashSet>>,
            grow = function_2::<TNode<OrderedHashSet>>::construct::<CollectionsBuiltinsAssemblerAddToSetTableClosure>(
                CollectionsBuiltinsAssemblerAddToSetTableClosure { this_: this, context, table, method_name }
            )
        );
        rt::object!(
            function_99,
            store_at_new_entry = function_99::construct::<CollectionsBuiltinsAssemblerAddToSetTableClosure_2>(
                CollectionsBuiltinsAssemblerAddToSetTableClosure_2 { this_: this, key }
            )
        );
        rt::object!(
            function_99,
            store_at_existing_entry = function_99::construct::<CollectionsBuiltinsAssemblerAddToSetTableClosure_3>(
                CollectionsBuiltinsAssemblerAddToSetTableClosure_3 { _empty: 0 }
            )
        );
        Self::add_to_ordered_hash_table::<
            OrderedHashSet,
            { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        >(this, table, key, grow, store_at_new_entry, store_at_existing_entry)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddToSetTableClosure {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: TNode<Object>,
    pub table: TNode<OrderedHashSet>,
    pub method_name: TNode<String>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerAddToSetTableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        let new_table =
            <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_set_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssembler::call_runtime_function_id::<OrderedHashSet, String, Object>(
                    &raw mut (*(*this).this_).base.base.base_code_assembler,
                    FunctionId::OrderedHashSetGrow,
                    (*this).context,
                    (*this).table,
                    (*this).method_name,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // TODO(v8:13556): check if the table is updated and remove pointer to the
        // new table.
        new_table
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddToSetTableClosure_2 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerAddToSetTableClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::unsafe_store_key_in_ordered_hash_set_entry(
            (*this).this_,
            table,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                (*this).key,
            )),
            entry_start,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddToSetTableClosure_3 {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<OrderedHashSet>, 0> for CollectionsBuiltinsAssemblerAddToSetTableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        CollectionsBuiltinsAssemblerAddToSetTableClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashSet>, TNode<IntPtrT>> for CollectionsBuiltinsAssemblerAddToSetTableClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssemblerAddToSetTableClosure_2::call(this, table, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn store_key_in_ordered_hash_set_entry(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
            entry_start,
            key,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            TAGGED_SIZE.wrapping_mul(OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index()),
            check_bounds,
        );
    }

    pub unsafe fn load_value_from_ordered_hash_map_entry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<UnionHeapNumberArrayList> {
        <CodeAssemblerCheckedNode<Object, true>>::to_smi_union_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                &raw mut (*this).base.base,
                TNode::<FixedArray>::from_t_node_ordered_hash_map(table),
                entry,
                TAGGED_SIZE.wrapping_mul(
                    OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index()
                        .wrapping_add(OrderedHashMap::VALUE_OFFSET),
                ),
                check_bounds,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetPrototypeDeleteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2133,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeDelete);
        SetPrototypeDeleteAssembler::generate_set_prototype_delete_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeDeleteAssembler {
    pub unsafe fn generate_set_prototype_delete_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1439_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2032_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1402_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            function_2::<TNode<BoolT>>::construct::<GenerateSetPrototypeDeleteImplClosure>(
                t.p(),
                GenerateSetPrototypeDeleteImplClosure { this_: this, key: &raw const key },
            );
            CodeStubAssembler::check_2(
                &raw mut (*this).base.base.base,
                t.live(),
                c"TaggedNotEqual(key, HashTableHoleConstant())".as_ptr(),
                initializer_list::<PairObjectTNodeStr>::new(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1626_VALUE.p() }),
            );
        }
        let table = CodeStubAssembler::load_object_field_ordered_hash_set(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table) as i32,
        );
        rt::object!(
            not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let number_of_elements = CollectionsBuiltinsAssembler::delete_from_set_table(
            this as *mut CollectionsBuiltinsAssembler,
            TNode::<Object>::from_t_node_context(context),
            table,
            key,
            not_found,
        );
        let number_of_buckets =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element(
                    &raw mut (*this).base.base.base,
                    TNode::<FixedArray>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // If there fewer elements than #buckets / 2, shrink the table.
        rt::object!(
            shrink = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                &raw mut (*this).base.base.base,
                CodeStubAssembler::smi_add(&raw mut (*this).base.base.base, number_of_elements, number_of_elements),
                number_of_buckets,
            )),
            shrink,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, shrink);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            FunctionId::SetShrink,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateSetPrototypeDeleteImplClosure {
    pub this_: *mut SetPrototypeDeleteAssembler,
    pub key: *const TNode<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl GenerateSetPrototypeDeleteImplClosure {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::tagged_not_equal(
            &raw mut (*(*this).this_).base.base.base,
            TNode::<UnionObject>::from_t_node_js_any(*(*this).key),
            TNode::<UnionObject>::from_t_node_hash_table_hole(CodeStubAssembler::hash_table_hole_constant(
                &raw mut (*(*this).this_).base.base.base,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_327_VALUE.p() }),
        )
    }
}

#[cfg(feature = "builtins")]
impl SetPrototypeDeleteAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_30,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_DELETE_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeDeleteAssembler) { SetPrototypeDeleteAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeDeleteAssemblerVtable {
            destroy: SetPrototypeDeleteAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeDeleteAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<BoolT>, 0> for GenerateSetPrototypeDeleteImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { GenerateSetPrototypeDeleteImplClosure::call(this) }
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    pub unsafe fn delete_from_set_table(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<UnionHeapNumberBigInt>,
        not_found: *mut CodeAssemblerLabel,
    ) -> TNode<Smi> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position_or_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            entry_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base_code_assembler)
        );
        Self::try_lookup_ordered_hash_table_index::<
            OrderedHashSet,
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        >(this, table, key, entry_start_position_or_hash, entry_found, not_found);
        bind_2!(this, entry_found);
        // If we found the entry, mark the entry as deleted.
        Self::store_key_in_ordered_hash_set_entry(
            this,
            table,
            TNode::<Object>::from_t_node_hash_table_hole(CodeStubAssembler::hash_table_hole_constant(
                &raw mut (*this).base.base,
            )),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            CheckBounds::Always,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = CodeStubAssembler::smi_sub(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
            number_of_elements,
        );
        let number_of_deleted = CodeStubAssembler::smi_add(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
                    OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<
                        { OrderedHashSet::PREFIX_SIZE },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements_offset::<{ OrderedHashSet::PREFIX_SIZE }>(
            ),
            number_of_deleted,
        );
        number_of_elements
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.entries
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeEntries(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        rt::object!(assembler = MapPrototypeEntriesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2202,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeEntries);
        MapPrototypeEntriesAssembler::generate_map_prototype_entries_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeEntriesAssembler {
    pub unsafe fn generate_map_prototype_entries_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_702_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_706_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.entries".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(
                CollectionsBuiltinsAssembler::allocate_js_collection_iterator_js_map_iterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.entries
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_104,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeEntriesAssembler) { MapPrototypeEntriesAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeEntriesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeEntriesAssemblerVtable {
            destroy: MapPrototypeEntriesAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeEntriesAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-map.prototype.size
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeGetSize(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        rt::object!(assembler = MapPrototypeGetSizeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeGetSize".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2212,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGetSize);
        MapPrototypeGetSizeAssembler::generate_map_prototype_get_size_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeGetSizeAssembler {
    pub unsafe fn generate_map_prototype_get_size_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1862_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_447_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"get Map.prototype.size".as_ptr(),
        );
        let table = CodeStubAssembler::load_object_field_ordered_hash_map(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table) as i32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_ordered_hash_map(table),
                OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset(),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_106,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeGetSizeAssembler) { MapPrototypeGetSizeAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetSizeAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeGetSizeAssemblerVtable {
            destroy: MapPrototypeGetSizeAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeGetSizeAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.forEach
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeForEach(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        rt::object!(assembler = MapPrototypeForEachAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeForEach".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2223,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeForEach);
        MapPrototypeForEachAssembler::generate_map_prototype_for_each_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeForEachAssembler {
    pub unsafe fn generate_map_prototype_for_each_impl(this: *mut Self) {
        let method_name: *const i8 = c"Map.prototype.forEach".as_ptr();
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::JSActualArgumentsCount,
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_330_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base.base, argc));
        let receiver = CodeStubArguments::get_receiver(args);
        let callback = CodeStubArguments::get_optional_argument_value_i32(args, 0);
        let this_arg = CodeStubArguments::get_optional_argument_value_i32(args, 1);
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(receiver),
            instance_types::JS_MAP_TYPE,
            method_name,
        );
        // Ensure that {callback} is actually callable.
        rt::object!(
            callback_not_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(callback),
            )),
            callback_not_callable,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                &raw mut (*this).base.base.base,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        callback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            callback_not_callable,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashMap>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashMap>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            >(
                <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_map_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        CodeStubAssembler::load_object_field(
                            &raw mut (*this).base.base.base,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                    &raw mut (*this).base.base.base.base_code_assembler,
                                    receiver,
                                    rt::EMPTY.as_ptr()
                                )
                            ),
                            offset_of!(JSMap, base.table) as i32
                        ),
                        rt::EMPTY.as_ptr()
                    )
                ),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_index as *mut CodeAssemblerVariable, var_table as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
        let mut table = TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table);
        {
            rt::temp!(t, function_98);
            let mut t_2 = CollectionsBuiltinsAssembler::transition_ordered_hash_map(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                {
                    function_98::construct::<GenerateMapPrototypeForEachImplClosure>(
                        t.p(),
                        GenerateMapPrototypeForEachImplClosure { _empty: 0 },
                    );
                    t.live()
                },
            );
            TupleIntPtrTTNodeRefOrderedHashMap::assign_pair(
                &mut tie::<*mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
                &raw mut t_2,
            );
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t = CollectionsBuiltinsAssembler::next_skip_hash_table_holes::<
            OrderedHashMap,
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
        >(this as *mut CollectionsBuiltinsAssembler, table, index, done_loop);
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut entry_key,
                &raw mut entry_start_position,
                &raw mut index,
            ),
            &raw mut t,
        );
        // Load the entry value as well.
        let entry_value = TNode::<Object>::from_t_node_smi_union_object_2(
            CollectionsBuiltinsAssembler::load_value_from_ordered_hash_map_entry(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                entry_start_position,
                CheckBounds::Always,
            ),
        );
        // Invoke the {callback} passing the {entry_key}, {entry_value} and the
        // {receiver}.
        CodeStubAssembler::call_js_any_context::<
            UnionHeapNumberBigInt,
            Object,
            UnionHeapNumberBigInt,
            UnionHeapNumberBigInt,
        >(&raw mut (*this).base.base.base, context, callback, this_arg, entry_value, entry_key, receiver);
        // Continue with the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::assign(var_index, index);
        TypedCodeAssemblerVariable::<OrderedHashMap>::assign(var_table, table);
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, done_loop);
        CodeStubArguments::pop_and_return(
            args,
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, callback_not_callable);
        CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            FunctionId::ThrowCalledNonCallable,
            TNode::<Object>::from_t_node_context(context),
            callback,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateMapPrototypeForEachImplClosure {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
impl MapPrototypeForEachAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut MapPrototypeForEachAssembler) { MapPrototypeForEachAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeForEachAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeForEachAssemblerVtable {
            destroy: MapPrototypeForEachAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeForEachAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.keys
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeKeys(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        rt::object!(assembler = MapPrototypeKeysAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeKeys".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2284,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeKeys);
        MapPrototypeKeysAssembler::generate_map_prototype_keys_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeKeysAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeKeysAssembler {
    pub unsafe fn generate_map_prototype_keys_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1948_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1877_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.keys".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(
                CollectionsBuiltinsAssembler::allocate_js_collection_iterator_js_map_iterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    ContextField::MAP_KEY_ITERATOR_MAP_INDEX as i32,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_KEYS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.keys
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_107,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeKeysAssembler) { MapPrototypeKeysAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_KEYS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeKeysAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeKeysAssemblerVtable {
            destroy: MapPrototypeKeysAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeKeysAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.values
    #[cfg(feature = "builtins")]
    pub unsafe fn MapPrototypeValues(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        rt::object!(assembler = MapPrototypeValuesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2293,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeValues);
        MapPrototypeValuesAssembler::generate_map_prototype_values_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapPrototypeValuesAssembler {
    pub unsafe fn generate_map_prototype_values_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1468_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_532_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.values".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(
                CollectionsBuiltinsAssembler::allocate_js_collection_iterator_js_map_iterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    ContextField::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_PROTOTYPE_VALUES_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.values
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_108,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapPrototypeValuesAssembler) { MapPrototypeValuesAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_PROTOTYPE_VALUES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<MapPrototypeValuesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeValuesAssemblerVtable {
            destroy: MapPrototypeValuesAssembler::destroy,
            delete: |p0| unsafe {
                MapPrototypeValuesAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    #[cfg(feature = "builtins")]
    pub unsafe fn MapIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        rt::object!(assembler = MapIteratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MapIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2303,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::MapIteratorPrototypeNext);
        MapIteratorPrototypeNextAssembler::generate_map_iterator_prototype_next_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl MapIteratorPrototypeNextAssembler {
    pub unsafe fn generate_map_iterator_prototype_next_impl(this: *mut Self) {
        let method_name: *const i8 = c"Map Iterator.prototype.next".as_ptr();
        let maybe_receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1664_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1880_VALUE.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSMapIterator.
        rt::object!(
            if_receiver_valid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_receiver_invalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_object(maybe_receiver),
            )),
            if_receiver_invalid,
            GotoHint::None,
        );
        let receiver_instance_type = CodeStubAssembler::load_instance_type(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            BranchHint::None,
        );
        bind_3!(this, if_receiver_invalid);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base.base_code_assembler,
                method_name,
            )),
            optional::<TNode<Object>>::from_v_2(maybe_receiver),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind_3!(this, if_receiver_valid);
        let receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_map_iterator_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base.base_code_assembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ));
        // Check if the {receiver} is exhausted.
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    &raw mut (*this).base.base.base
                )),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base.base.base
                )),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            return_value = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_done as *mut CodeAssemblerVariable, var_value as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_entry = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = CollectionsBuiltinsAssembler::transition_and_update_js_map_iterator(
            this as *mut CollectionsBuiltinsAssembler,
            receiver,
        );
        TupleIntPtrTTNodeRefOrderedHashMap::assign_pair(
            &mut tie::<*mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
            &raw mut t,
        );
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_2 = CollectionsBuiltinsAssembler::next_skip_hash_table_holes::<
                OrderedHashMap,
                2,
                { OrderedHashMap::PREFIX_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            >(this as *mut CollectionsBuiltinsAssembler, table, index, return_end);
            TupleIntPtrTTNodeRefObject::assign_js_any(
                &mut tie_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                    &raw mut entry_key,
                    &raw mut entry_start_position,
                    &raw mut index,
                ),
                &raw mut t_2,
            );
        }
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator(receiver),
            offset_of!(JSCollectionIterator, index) as i32,
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base.base, index),
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_value, entry_key);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            var_done,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Check how to return the {key} (depending on {receiver} type).
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            return_value,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            TNode::<Object>::from_t_node_smi_union_object_2(
                CollectionsBuiltinsAssembler::load_value_from_ordered_hash_map_entry(
                    this as *mut CollectionsBuiltinsAssembler,
                    table,
                    entry_start_position,
                    CheckBounds::Always,
                ),
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            BranchHint::None,
        );
        bind_3!(this, return_entry);
        let result = CodeStubAssembler::allocate_js_iterator_result_for_entry(
            &raw mut (*this).base.base.base,
            context,
            entry_key,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_3!(this, return_value);
        let result = CodeStubAssembler::allocate_js_iterator_result(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Boolean>::value(var_done),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_3!(this, return_end);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator(receiver),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashMap,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, return_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MAP_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_103,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut MapIteratorPrototypeNextAssembler) { MapIteratorPrototypeNextAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static MAP_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<MapIteratorPrototypeNextAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MapIteratorPrototypeNextAssemblerVtable {
        destroy: MapIteratorPrototypeNextAssembler::destroy,
        delete: |p0| unsafe {
            MapIteratorPrototypeNextAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeHas(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetPrototypeHasAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2377,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeHas);
        SetPrototypeHasAssembler::generate_set_prototype_has_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeHasAssembler {
    pub unsafe fn generate_set_prototype_has_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_391_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_577_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_857_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.has".as_ptr(),
        );
        let table =
            <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_set_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(JSMap, base.table) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CollectionsBuiltinsAssembler::table_has_key_ordered_hash_set(
                this as *mut CollectionsBuiltinsAssembler,
                TNode::<Object>::from_t_node_context(context),
                table,
                key,
            )),
            if_found,
            if_not_found,
            BranchHint::None,
        );
        bind_3!(this, if_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, if_not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_31,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeHasAssembler) { SetPrototypeHasAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeHasAssemblerVtable {
            destroy: SetPrototypeHasAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeHasAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Checks if the set/map contains a key.
    pub unsafe fn table_has_key_ordered_hash_set(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        key: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<BoolT> {
        let index = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin::<OrderedHashSet, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::FindOrderedHashSetEntry,
                context,
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::smi_greater_than_or_equal(
            &raw mut (*this).base.base,
            index,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        )
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.entries
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeEntries(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        rt::object!(assembler = SetPrototypeEntriesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2407,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeEntries);
        SetPrototypeEntriesAssembler::generate_set_prototype_entries_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeEntriesAssembler {
    pub unsafe fn generate_set_prototype_entries_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_555_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1177_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.entries".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(
                CollectionsBuiltinsAssembler::allocate_js_collection_iterator_js_set_iterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_113,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeEntriesAssembler) { SetPrototypeEntriesAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_ENTRIES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeEntriesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeEntriesAssemblerVtable {
            destroy: SetPrototypeEntriesAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeEntriesAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-set.prototype.size
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeGetSize(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        rt::object!(assembler = SetPrototypeGetSizeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeGetSize".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2417,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeGetSize);
        SetPrototypeGetSizeAssembler::generate_set_prototype_get_size_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeGetSizeAssembler {
    pub unsafe fn generate_set_prototype_get_size_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_763_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_159_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"get Set.prototype.size".as_ptr(),
        );
        let table = CodeStubAssembler::load_object_field_ordered_hash_set(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table) as i32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_ordered_hash_set(table),
                OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset(),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_115,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeGetSizeAssembler) { SetPrototypeGetSizeAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_GET_SIZE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeGetSizeAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeGetSizeAssemblerVtable {
            destroy: SetPrototypeGetSizeAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeGetSizeAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.foreach
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeForEach(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        rt::object!(assembler = SetPrototypeForEachAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeForEach".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2428,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeForEach);
        SetPrototypeForEachAssembler::generate_set_prototype_for_each_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeForEachAssembler {
    pub unsafe fn generate_set_prototype_for_each_impl(this: *mut Self) {
        let method_name: *const i8 = c"Set.prototype.forEach".as_ptr();
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::JSActualArgumentsCount,
        );
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_540_VALUE.p() }),
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base.base, argc));
        let receiver = CodeStubArguments::get_receiver(args);
        let callback = CodeStubArguments::get_optional_argument_value_i32(args, 0);
        let this_arg = CodeStubArguments::get_optional_argument_value_i32(args, 1);
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(receiver),
            instance_types::JS_SET_TYPE,
            method_name,
        );
        // Ensure that {callback} is actually callable.
        rt::object!(
            callback_not_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(callback),
            )),
            callback_not_callable,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                &raw mut (*this).base.base.base,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        callback,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            callback_not_callable,
            GotoHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashSet>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashSet>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            >(
                <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_set_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        CodeStubAssembler::load_object_field(
                            &raw mut (*this).base.base.base,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                    &raw mut (*this).base.base.base.base_code_assembler,
                                    receiver,
                                    rt::EMPTY.as_ptr()
                                )
                            ),
                            offset_of!(JSSet, base.table) as i32
                        ),
                        rt::EMPTY.as_ptr()
                    )
                ),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_index as *mut CodeAssemblerVariable, var_table as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
        let mut table = TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table);
        {
            rt::temp!(t, function_99);
            let mut t_2 = CollectionsBuiltinsAssembler::transition_ordered_hash_set(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                {
                    function_99::construct::<GenerateSetPrototypeForEachImplClosure>(
                        t.p(),
                        GenerateSetPrototypeForEachImplClosure { _empty: 0 },
                    );
                    t.live()
                },
            );
            TupleIntPtrTTNodeRefOrderedHashSet::assign_pair(
                &mut tie::<*mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
                &raw mut t_2,
            );
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<UnionHeapNumberBigInt>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t = CollectionsBuiltinsAssembler::next_skip_hash_table_holes::<
            OrderedHashSet,
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
        >(this as *mut CollectionsBuiltinsAssembler, table, index, done_loop);
        TupleIntPtrTTNodeRefJSAny::assign_js_any(
            &mut tie_3::<*mut TNode<UnionHeapNumberBigInt>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                &raw mut entry_key,
                &raw mut entry_start_position,
                &raw mut index,
            ),
            &raw mut t,
        );
        // Invoke the {callback} passing the {entry_key} (twice) and the {receiver}.
        CodeStubAssembler::call_js_any_context::<
            UnionHeapNumberBigInt,
            UnionHeapNumberBigInt,
            UnionHeapNumberBigInt,
            UnionHeapNumberBigInt,
        >(&raw mut (*this).base.base.base, context, callback, this_arg, entry_key, entry_key, receiver);
        // Continue with the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::assign(var_index, index);
        TypedCodeAssemblerVariable::<OrderedHashSet>::assign(var_table, table);
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        bind_3!(this, done_loop);
        CodeStubArguments::pop_and_return(
            args,
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, callback_not_callable);
        CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            FunctionId::ThrowCalledNonCallable,
            TNode::<Object>::from_t_node_context(context),
            callback,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateSetPrototypeForEachImplClosure {
    pub _empty: u8,
}

#[cfg(feature = "builtins")]
impl SetPrototypeForEachAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeForEachAssembler) { SetPrototypeForEachAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_FOR_EACH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeForEachAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeForEachAssemblerVtable {
            destroy: SetPrototypeForEachAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeForEachAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.values
    #[cfg(feature = "builtins")]
    pub unsafe fn SetPrototypeValues(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        rt::object!(assembler = SetPrototypeValuesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2484,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeValues);
        SetPrototypeValuesAssembler::generate_set_prototype_values_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetPrototypeValuesAssembler {
    pub unsafe fn generate_set_prototype_values_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1257_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_203_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.values".as_ptr(),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(
                CollectionsBuiltinsAssembler::allocate_js_collection_iterator_js_set_iterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    ContextField::SET_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_116,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_PROTOTYPE_VALUES_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetPrototypeValuesAssembler) { SetPrototypeValuesAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_PROTOTYPE_VALUES_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<SetPrototypeValuesAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeValuesAssemblerVtable {
            destroy: SetPrototypeValuesAssembler::destroy,
            delete: |p0| unsafe {
                SetPrototypeValuesAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
    #[cfg(feature = "builtins")]
    pub unsafe fn SetIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        rt::object!(assembler = SetIteratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2494,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::SetIteratorPrototypeNext);
        SetIteratorPrototypeNextAssembler::generate_set_iterator_prototype_next_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl SetIteratorPrototypeNextAssembler {
    pub unsafe fn generate_set_iterator_prototype_next_impl(this: *mut Self) {
        let method_name: *const i8 = c"Set Iterator.prototype.next".as_ptr();
        let maybe_receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_905_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_929_VALUE.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSSetIterator.
        rt::object!(
            if_receiver_valid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_receiver_invalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_object(maybe_receiver),
            )),
            if_receiver_invalid,
            GotoHint::None,
        );
        let receiver_instance_type = CodeStubAssembler::load_instance_type(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            BranchHint::None,
        );
        bind_3!(this, if_receiver_invalid);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::IncompatibleMethodReceiver,
            optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base.base_code_assembler,
                method_name,
            )),
            optional::<TNode<Object>>::from_v_2(maybe_receiver),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind_3!(this, if_receiver_valid);
        let receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_set_iterator_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base.base_code_assembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ));
        // Check if the {receiver} is exhausted.
        rt::object!(
            TypedCodeAssemblerVariable<Boolean>,
            var_done = TypedCodeAssemblerVariable::<Boolean>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 },
            >(
                TNode::<Boolean>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                    &raw mut (*this).base.base.base
                )),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                    &raw mut (*this).base.base.base
                )),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            return_value = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_done as *mut CodeAssemblerVariable, var_value as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_entry = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t = CollectionsBuiltinsAssembler::transition_and_update_js_set_iterator(
            this as *mut CollectionsBuiltinsAssembler,
            receiver,
        );
        TupleIntPtrTTNodeRefOrderedHashSet::assign_pair(
            &mut tie::<*mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>(&raw mut table, &raw mut index),
            &raw mut t,
        );
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_2 = CollectionsBuiltinsAssembler::next_skip_hash_table_holes::<
                OrderedHashSet,
                1,
                { OrderedHashSet::PREFIX_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            >(this as *mut CollectionsBuiltinsAssembler, table, index, return_end);
            TupleIntPtrTTNodeRefObject::assign_js_any(
                &mut tie_3::<*mut TNode<Object>, *mut TNode<IntPtrT>, *mut TNode<IntPtrT>>(
                    &raw mut entry_key,
                    &raw mut entry_start_position,
                    &raw mut index,
                ),
                &raw mut t_2,
            );
        }
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator(receiver),
            offset_of!(JSCollectionIterator, index) as i32,
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base.base, index),
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_value, entry_key);
        TypedCodeAssemblerVariable::<Boolean>::assign(
            var_done,
            TNode::<Boolean>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Check how to return the {key} (depending on {receiver} type).
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            BranchHint::None,
        );
        bind_3!(this, return_entry);
        let result = CodeStubAssembler::allocate_js_iterator_result_for_entry(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_3!(this, return_value);
        let result = CodeStubAssembler::allocate_js_iterator_result(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Boolean>::value(var_done),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(result),
        );
        bind_3!(this, return_end);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator(receiver),
            offset_of!(JSCollectionIterator, table) as i32,
            RootIndex::EmptyOrderedHashSet,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, return_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_112,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SET_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut SetIteratorPrototypeNextAssembler) { SetIteratorPrototypeNextAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static SET_ITERATOR_PROTOTYPE_NEXT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<SetIteratorPrototypeNextAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetIteratorPrototypeNextAssemblerVtable {
        destroy: SetIteratorPrototypeNextAssembler::destroy,
        delete: |p0| unsafe {
            SetIteratorPrototypeNextAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn FindOrderedHashMapEntry(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FindOrderedHashMapEntryAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FindOrderedHashMapEntry".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2638,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::FindOrderedHashMapEntry);
        FindOrderedHashMapEntryAssembler::generate_find_ordered_hash_map_entry_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashMapEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl FindOrderedHashMapEntryAssembler {
    pub unsafe fn generate_find_ordered_hash_map_entry_impl(this: *mut Self) {
        let table = Self::parameter::<OrderedHashMap>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_48::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1024_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_48::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1461_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            entry_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CollectionsBuiltinsAssembler::try_lookup_ordered_hash_table_index::<
            OrderedHashMap,
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        >(this as *mut CollectionsBuiltinsAssembler, table, key, entry_start_position, entry_found, not_found);
        bind_3!(this, entry_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position),
            )),
        );
        bind_3!(this, not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const FIND_ORDERED_HASH_MAP_ENTRY_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_48,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut FindOrderedHashMapEntryAssembler) { FindOrderedHashMapEntryAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static FIND_ORDERED_HASH_MAP_ENTRY_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<FindOrderedHashMapEntryAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FindOrderedHashMapEntryAssemblerVtable {
        destroy: FindOrderedHashMapEntryAssembler::destroy,
        delete: |p0| unsafe {
            FindOrderedHashMapEntryAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn FindOrderedHashSetEntry(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FindOrderedHashSetEntryAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FindOrderedHashSetEntry".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2656,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::FindOrderedHashSetEntry);
        FindOrderedHashSetEntryAssembler::generate_find_ordered_hash_set_entry_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashSetEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl FindOrderedHashSetEntryAssembler {
    pub unsafe fn generate_find_ordered_hash_set_entry_impl(this: *mut Self) {
        let table = Self::parameter::<OrderedHashSet>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_49::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1410_VALUE.p() }),
        );
        let original_key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_49::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_585_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            entry_start_position = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            entry_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CollectionsBuiltinsAssembler::try_lookup_ordered_hash_table_index::<
            OrderedHashSet,
            1,
            { OrderedHashSet::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        >(this as *mut CollectionsBuiltinsAssembler, table, key, entry_start_position, entry_found, not_found);
        bind_3!(this, entry_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position),
            )),
        );
        bind_3!(this, not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CollectionsBuiltinsAssembler::destroy(this as *mut CollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::construct(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const FIND_ORDERED_HASH_SET_ENTRY_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_49,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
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
    unsafe fn destroy(this: *mut FindOrderedHashSetEntryAssembler) { FindOrderedHashSetEntryAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static FIND_ORDERED_HASH_SET_ENTRY_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<FindOrderedHashSetEntryAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FindOrderedHashSetEntryAssemblerVtable {
        destroy: FindOrderedHashSetEntryAssembler::destroy,
        delete: |p0| unsafe {
            FindOrderedHashSetEntryAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut CollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssembler {
    /// Adds {value} to a FixedArray keyed by {key} in {groups}.
    ///
    /// Utility used by Object.groupBy and Map.groupBy.
    pub unsafe fn add_value_to_keyed_group(
        this: *mut Self,
        context: TNode<Context>,
        groups: TNode<OrderedHashMap>,
        original_key: TNode<UnionHeapNumberBigInt>,
        value: TNode<Object>,
        method_name: TNode<String>,
    ) -> TNode<OrderedHashMap> {
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            key = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(original_key, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            function_2<TNode<OrderedHashMap>>,
            grow = function_2::<TNode<OrderedHashMap>>::construct::<
                CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure,
            >(CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure {
                this_: this,
                context: &raw const context,
                groups: &raw const groups,
                method_name: &raw const method_name
            })
        );
        rt::object!(
            function_98,
            store_at_new_entry = function_98::construct::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2>(
                CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2 { this_: this, key, value }
            )
        );
        rt::object!(
            function_98,
            store_at_existing_entry = function_98::construct::<CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3>(
                CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3 { this_: this, key, value }
            )
        );
        Self::add_to_ordered_hash_table::<
            OrderedHashMap,
            { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            2,
            { OrderedHashMap::PREFIX_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        >(this, groups, key, grow, store_at_new_entry, store_at_existing_entry)
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: *const TNode<Context>,
    pub groups: *const TNode<OrderedHashMap>,
    pub method_name: *const TNode<String>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        let new_groups =
            <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_map_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssembler::call_runtime_function_id::<OrderedHashMap, String, Object>(
                    &raw mut (*(*this).this_).base.base.base_code_assembler,
                    FunctionId::OrderedHashMapGrow,
                    TNode::<Object>::from_t_node_context(*(*this).context),
                    *(*this).groups,
                    *(*this).method_name,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // The groups OrderedHashMap is not escaped to user script while grouping
        // items, so there can't be live iterators. So we don't need to keep the
        // pointer from the old table to the new one.
        rt::object!(
            did_grow = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*(*this).this_).base.base,
                TNode::<UnionObject>::from_t_node_ordered_hash_map(*(*this).groups),
                TNode::<UnionObject>::from_t_node_ordered_hash_map(new_groups),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_575_VALUE.p() }),
            )),
            done,
            did_grow,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, did_grow);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_ordered_hash_map(*(*this).groups),
            OrderedHashTable::<OrderedHashMap, 2>::next_table_offset::<{ OrderedHashMap::PREFIX_SIZE }>(),
            CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base.base_code_assembler, 0),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base, done);
        new_groups
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
    pub value: TNode<Object>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        let array = CodeStubAssembler::allocate_array_list(
            &raw mut (*(*this).this_).base.base,
            CodeAssembler::uint32_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::array_list_set(
            &raw mut (*(*this).this_).base.base,
            array,
            CodeAssembler::uint32_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 0),
            (*this).value,
        );
        CodeStubAssembler::array_list_set_length(
            &raw mut (*(*this).this_).base.base,
            array,
            CodeAssembler::uint32_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 1),
        );
        CollectionsBuiltinsAssembler::store_key_value_in_ordered_hash_map_entry(
            (*this).this_,
            table,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                (*this).key,
            )),
            TNode::<Object>::from_t_node_array_list(array),
            entry_start,
            CheckBounds::Always,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
    pub value: TNode<Object>,
}

#[cfg(feature = "builtins")]
impl CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        let array = <CodeAssemblerCheckedNode<UnionHeapNumberArrayList, true>>::to_array_list_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberArrayList>(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CollectionsBuiltinsAssembler::load_value_from_ordered_hash_map_entry(
                    (*this).this_,
                    table,
                    entry_start,
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let new_array = CodeStubAssembler::array_list_add(&raw mut (*(*this).this_).base.base, array, (*this).value);
        CollectionsBuiltinsAssembler::store_key_value_in_ordered_hash_map_entry(
            (*this).this_,
            table,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                (*this).key,
            )),
            TNode::<Object>::from_t_node_array_list(new_array),
            entry_start,
            CheckBounds::Always,
        );
    }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<OrderedHashMap>, 0> for CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure::call(this)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>> for CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_2::call(this, table, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<OrderedHashMap>, TNode<IntPtrT>> for CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssemblerAddValueToKeyedGroupClosure_3::call(this, table, entry_start)
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn add_entry(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        key: TNode<Object>,
        value: TNode<Object>,
        number_of_elements: TNode<Int32T>,
    ) {
        // See EphemeronHashTable::AddEntry().
        let value_index = Self::value_index_from_key_index(this, key_index);
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            key_index,
            key,
            WriteBarrierMode::UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
            0,
        );
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            value_index,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
        // See HashTableBase::element_added().
        CodeStubAssembler::unsafe_store_fixed_array_element(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            CodeStubAssembler::smi_from_int32(&raw mut (*this).base.base, number_of_elements),
        );
    }

    pub unsafe fn get_hash(
        this: *mut Self,
        key: TNode<HeapObject>,
        if_no_hash: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_hash = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_symbol = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(&raw mut (*this).base.base, key)),
            if_symbol,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_js_receiver_identity_hash(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base.base_code_assembler,
                                key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        if_no_hash,
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, return_result);
        CodeStubAssembler::bind(&raw mut (*this).base.base, if_symbol);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_name_hash_assume_computed(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base.base_code_assembler,
                                key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, return_result);
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_result);
        TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash)
    }

    pub unsafe fn allocate_table(
        this: *mut Self,
        variant: BaseCollectionsAssemblerVariant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        // See HashTable::New().
        let capacity = CodeStubAssembler::hash_table_compute_capacity(&raw mut (*this).base.base, at_least_space_for);
        // See HashTable::new_internal().
        let length = Self::key_index_from_entry(this, capacity);
        let table =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                    &raw mut (*this).base.base,
                    ElementsKind::HOLEY_ELEMENTS,
                    length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let map = CodeAssembler::heap_constant_no_hole::<Map>(
            &raw mut (*this).base.base.base_code_assembler,
            EphemeronHashTable::get_map(Isolate::roots_table(CodeAssembler::isolate(
                &raw const (*this).base.base.base_code_assembler,
            ))),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_fixed_array(table),
            map,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                0,
            )),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                0,
            )),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::CAPACITY_INDEX,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int_ptr(&raw mut (*this).base.base, capacity)),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        let start = Self::key_index_from_entry(
            this,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        CodeStubAssembler::fill_fixed_array_with_value(
            &raw mut (*this).base.base,
            ElementsKind::HOLEY_ELEMENTS,
            table,
            start,
            length,
            RootIndex::UndefinedValue,
        );
        TNode::from_t_node_fixed_array(table)
    }

    /// Generates and sets the identity for a JSRececiver.
    pub unsafe fn create_identity_hash(this: *mut Self, key: TNode<Object>) -> TNode<Smi> {
        let function_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::jsreceiver_create_identity_hash(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        <CodeAssemblerCheckedNode<Object, false>>::to_smi_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_c_function_node::<ExternalReference, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                function_addr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_tagged),
                make_pair::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                make_pair::<MachineType, TNode<Object>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn entry_mask(this: *mut Self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base.base_code_assembler,
            capacity,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
        )
    }

    pub unsafe fn coefficient(this: *mut Self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        const { assert!(EphemeronHashTableShape::DO_HASH_SPREADING) };
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            coeff = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                coeff as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    1i32.wrapping_shl(*HASH_BITS.p()) as isize,
                )),
            )),
            done,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            coeff,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::word_shr_word_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(capacity),
                    TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        *HASH_BITS.p() as isize,
                    )),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
        TypedCodeAssemblerVariable::<IntPtrT>::value(coeff)
    }

    pub unsafe fn find_key_index(
        this: *mut Self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        key_compare: *const function_96,
    ) -> TNode<IntPtrT> {
        // See HashTable::FirstProbe().
        let entry_mask = Self::entry_mask(this, capacity);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::word_and(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::int_ptr_mul(
                        &raw mut (*this).base.base.base_code_assembler,
                        key_hash,
                        Self::coefficient(this, capacity)
                    ),
                    entry_mask
                ),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_count = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_count as *mut CodeAssemblerVariable, var_entry as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        let key_index = Self::key_index_from_entry(this, TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry));
        let entry_key = CodeStubAssembler::unsafe_load_fixed_array_element(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                table,
                rt::EMPTY.as_ptr(),
            )),
            key_index,
            0,
        );
        function_96::call_5(key_compare, entry_key, if_found);
        // See HashTable::next_probe().
        CodeStubAssembler::increment::<IntPtrT>(&raw mut (*this).base.base, var_count, 1);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_entry,
            CodeAssembler::word_and(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_count),
                ),
                entry_mask,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, if_found);
        key_index
    }

    /// Builds code that finds an EphemeronHashTable entry available for a new
    /// entry.
    pub unsafe fn find_key_index_for_insertion(
        this: *mut Self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        // See HashTable::FindInsertionEntry().
        let is_not_live = FindKeyIndexForInsertionClosure { this_: this };
        {
            rt::temp!(t, function_96);
            function_96::construct::<FindKeyIndexForInsertionClosure>(t.p(), is_not_live);
            Self::find_key_index(this, table, key_hash, capacity, t.live())
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindKeyIndexForInsertionClosure {
    /// This is the negative form of BaseShape::is_live().
    pub this_: *mut WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl FindKeyIndexForInsertionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_found: *mut CodeAssemblerLabel) {
        // This is the negative form of BaseShape::is_live().
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_or_bool_t(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                CodeStubAssembler::is_the_hole(
                    &raw mut (*(*this).this_).base.base,
                    entry_key,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_923_VALUE.p() }),
                ),
                CodeStubAssembler::is_undefined(
                    &raw mut (*(*this).this_).base.base,
                    entry_key,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1488_VALUE.p() }),
                ),
            )),
            if_found,
            GotoHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<Object>, *mut CodeAssemblerLabel> for FindKeyIndexForInsertionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_found: *mut CodeAssemblerLabel) {
        FindKeyIndexForInsertionClosure::call(this, entry_key, if_found)
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    /// Builds code that finds the EphemeronHashTable entry with key that matches
    /// {key} and returns the entry's key index. If {key} cannot be found, jumps to
    /// {if_not_found}.
    pub unsafe fn find_key_index_for_key(
        this: *mut Self,
        table: TNode<HeapObject>,
        mut key: TNode<Object>,
        hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        mut if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        // See HashTable::FindEntry().
        let match_key_or_exit_on_empty =
            FindKeyIndexForKeyClosure { this_: this, if_not_found: &raw mut if_not_found, key: &raw mut key };
        {
            rt::temp!(t, function_96);
            function_96::construct::<FindKeyIndexForKeyClosure>(t.p(), match_key_or_exit_on_empty);
            Self::find_key_index(this, table, hash, capacity, t.live())
        }
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindKeyIndexForKeyClosure {
    pub this_: *mut WeakCollectionsBuiltinsAssembler,
    pub if_not_found: *mut *mut CodeAssemblerLabel,
    pub key: *mut TNode<Object>,
}

#[cfg(feature = "builtins")]
impl FindKeyIndexForKeyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_same: *mut CodeAssemblerLabel) {
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*(*this).this_).base.base,
                entry_key,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1917_VALUE.p() }),
            )),
            *(*this).if_not_found,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*(*this).this_).base.base,
                TNode::<UnionObject>::from_t_node_object(entry_key),
                TNode::<UnionObject>::from_t_node_object(*(*this).key),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_603_VALUE.p() }),
            )),
            if_same,
            GotoHint::None,
        );
    }
}

#[cfg(feature = "builtins")]
impl scope::Call<TNode<Object>, *mut CodeAssemblerLabel> for FindKeyIndexForKeyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_same: *mut CodeAssemblerLabel) {
        FindKeyIndexForKeyClosure::call(this, entry_key, if_same)
    }
}

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn key_index_from_entry(this: *mut Self, entry: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // See HashTable::key_at().
        // (entry * ENTRY_SIZE) + ELEMENTS_START_INDEX + ENTRY_KEY_INDEX
        CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_mul(
                &raw mut (*this).base.base.base_code_assembler,
                entry,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, ENTRY_SIZE as isize),
            ),
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                (ELEMENTS_START_INDEX + ENTRY_KEY_INDEX) as isize,
            ),
        )
    }

    pub unsafe fn load_number_of_elements(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        offset: i32,
    ) -> TNode<Int32T> {
        let number_of_elements = CodeStubAssembler::smi_to_int32(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
                    HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::int32_add(
            &raw mut (*this).base.base.base_code_assembler,
            number_of_elements,
            CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, offset),
        )
    }

    pub unsafe fn load_number_of_deleted(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        offset: i32,
    ) -> TNode<Int32T> {
        let number_of_deleted = CodeStubAssembler::smi_to_int32(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
                    HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::int32_add(
            &raw mut (*this).base.base.base_code_assembler,
            number_of_deleted,
            CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, offset),
        )
    }

    pub unsafe fn load_table(this: *mut Self, collection: TNode<JSWeakCollection>) -> TNode<EphemeronHashTable> {
        <CodeAssemblerCheckedNode<Object, true>>::to_ephemeron_hash_table_t_node(&mut CodeAssembler::cast_t_node::<
            Object,
        >(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_weak_collection(collection),
                offset_of!(JSWeakCollection, table) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn load_table_capacity(this: *mut Self, table: TNode<EphemeronHashTable>) -> TNode<IntPtrT> {
        CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element_i32(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
                    HashTableBase::CAPACITY_INDEX,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    pub unsafe fn insufficient_capacity_to_add(
        this: *mut Self,
        capacity: TNode<Int32T>,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<Word32T> {
        // This is the negative form of HashTable::has_sufficient_capacity_to_add().
        // Return true if:
        //   - more than 50% of the available space are deleted elements
        //   - less than 50% will be available
        let available =
            CodeAssembler::int32_sub(&raw mut (*this).base.base.base_code_assembler, capacity, number_of_elements);
        let half_available = CodeAssembler::signed(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::word32_shr_word32_t_i32(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(available),
                1,
            ),
        );
        let needed_available = CodeAssembler::signed(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::word32_shr_word32_t_i32(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(number_of_elements),
                1,
            ),
        );
        // deleted > half
        // elements + needed available > capacity
        TNode::from_t_node(CodeAssembler::word32_or_bool_t(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(number_of_deleted),
                TNode::<Word32T>::from_t_node_int32_t(half_available),
            ),
            CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_add(
                    &raw mut (*this).base.base.base_code_assembler,
                    number_of_elements,
                    needed_available,
                )),
                TNode::<Word32T>::from_t_node_int32_t(capacity),
            ),
        ))
    }

    pub unsafe fn remove_entry(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        number_of_elements: TNode<IntPtrT>,
    ) {
        // See EphemeronHashTable::remove_entry().
        let value_index = Self::value_index_from_key_index(this, key_index);
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            key_index,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base,
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            value_index,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base,
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        // See HashTableBase::element_removed().
        let number_of_deleted = Self::load_number_of_deleted(this, table, 1);
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int_ptr(
                &raw mut (*this).base.base,
                number_of_elements,
            )),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                number_of_deleted,
            )),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    pub unsafe fn should_rehash(
        this: *mut Self,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<BoolT> {
        // Rehash if more than 33% of the entries are deleted.
        CodeAssembler::int32_greater_than_or_equal(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_shl_i32(
                &raw mut (*this).base.base.base_code_assembler,
                number_of_deleted,
                1,
            )),
            TNode::<Word32T>::from_t_node_int32_t(number_of_elements),
        )
    }

    pub unsafe fn should_shrink(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
        number_of_elements: TNode<IntPtrT>,
    ) -> TNode<Word32T> {
        // See HashTable::Shrink().
        let quarter_capacity =
            CodeAssembler::word_shr_int_ptr_t(&raw mut (*this).base.base.base_code_assembler, capacity, 2);
        // Shrink to fit the number of elements if only a quarter of the
        // capacity is filled with elements.
        // Allocate a new dictionary with room for at least the current
        // number of elements. The allocation method will make sure that
        // there is extra room in the dictionary for additions. Don't go
        // lower than room for 16 elements.
        TNode::from_t_node(CodeAssembler::word32_and_bool_t(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::int_ptr_less_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(number_of_elements),
                TNode::<WordT>::from_t_node_int_ptr_t(quarter_capacity),
            ),
            CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(number_of_elements),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    16,
                )),
            ),
        ))
    }

    pub unsafe fn value_index_from_key_index(this: *mut Self, key_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            key_index,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                (ObjectHashTableShapeBase::ENTRY_VALUE_INDEX - ENTRY_KEY_INDEX) as isize,
            ),
        )
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2978,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakMapConstructor);
        WeakMapConstructorAssembler::generate_weak_map_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapConstructorAssembler {
    pub unsafe fn generate_weak_map_constructor_impl(this: *mut Self) {
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_643_VALUE.p() }),
        );
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1471_VALUE.p() }),
        );
        BaseCollectionsAssembler::generate_constructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssemblerVariant::WeakMap,
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::weak_map_string::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_MAP_CONSTRUCTOR_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakMapConstructorAssembler) { WeakMapConstructorAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapConstructorAssemblerVtable {
            destroy: WeakMapConstructorAssembler::destroy,
            delete: |p0| unsafe {
                WeakMapConstructorAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakSetConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakSetConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2988,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakSetConstructor);
        WeakSetConstructorAssembler::generate_weak_set_constructor_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakSetConstructorAssembler {
    pub unsafe fn generate_weak_set_constructor_impl(this: *mut Self) {
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_864_VALUE.p() }),
        );
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::JSActualArgumentsCount,
            )),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
        );
        BaseCollectionsAssembler::generate_constructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssemblerVariant::WeakSet,
            Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::weak_set_string::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_SET_CONSTRUCTOR_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakSetConstructorAssembler) { WeakSetConstructorAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_CONSTRUCTOR_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetConstructorAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetConstructorAssemblerVtable {
            destroy: WeakSetConstructorAssembler::destroy,
            delete: |p0| unsafe {
                WeakSetConstructorAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapLookupHashIndex(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapLookupHashIndexAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapLookupHashIndex".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2998,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakMapLookupHashIndex);
        WeakMapLookupHashIndexAssembler::generate_weak_map_lookup_hash_index_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapLookupHashIndexAssembler {
    pub unsafe fn generate_weak_map_lookup_hash_index_impl(this: *mut Self) {
        let table = Self::parameter::<EphemeronHashTable>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_52::Table,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1046_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_52::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1326_VALUE.p() }),
        );
        rt::object!(
            if_cannot_be_held_weakly = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(
            &raw mut (*this).base.base,
            key,
            if_cannot_be_held_weakly,
        );
        let hash = WeakCollectionsBuiltinsAssembler::get_hash(
            this as *mut WeakCollectionsBuiltinsAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_cannot_be_held_weakly,
        );
        let capacity =
            WeakCollectionsBuiltinsAssembler::load_table_capacity(this as *mut WeakCollectionsBuiltinsAssembler, table);
        let key_index = WeakCollectionsBuiltinsAssembler::find_key_index_for_key(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<HeapObject>::from_t_node_ephemeron_hash_table(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base.base,
                WeakCollectionsBuiltinsAssembler::value_index_from_key_index(
                    this as *mut WeakCollectionsBuiltinsAssembler,
                    key_index,
                ),
            )),
        );
        bind_3!(this, if_cannot_be_held_weakly);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_52,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_MAP_LOOKUP_HASH_INDEX_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakMapLookupHashIndexAssembler) { WeakMapLookupHashIndexAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_LOOKUP_HASH_INDEX_ASSEMBLER_VTABLE: rt::Const<
    (rt::VTable<WeakMapLookupHashIndexAssemblerVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapLookupHashIndexAssemblerVtable {
        destroy: WeakMapLookupHashIndexAssembler::destroy,
        delete: |p0| unsafe {
            WeakMapLookupHashIndexAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn table_get_if_exists(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSWeakMap>,
        table: TNode<EphemeronHashTable>,
        key: TNode<UnionHeapNumberBigInt>,
        if_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<UnionHeapNumberBigInt> {
        let index = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin::<EphemeronHashTable, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::WeakMapLookupHashIndex,
                TNode::<Object>::from_t_node_context(context),
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_smi(index),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base_code_assembler,
                    -1,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1211_VALUE.p() }),
            )),
            if_not_found,
            GotoHint::None,
        );
        let res =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
                    CodeStubAssembler::smi_untag(&raw mut (*this).base.base, index),
                    0,
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_found);
        res
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGet(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeGetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeGet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3031,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeGet);
        WeakMapPrototypeGetAssembler::generate_weak_map_prototype_get_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetAssembler {
    pub unsafe fn generate_weak_map_prototype_get_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_681_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_806_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
        );
        rt::object!(
            return_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.get".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_weak_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let res = TNode::<Object>::from_t_node_js_any(WeakCollectionsBuiltinsAssembler::table_get_if_exists(
            this as *mut WeakCollectionsBuiltinsAssembler,
            context,
            receiver,
            WeakCollectionsBuiltinsAssembler::load_table(
                this as *mut WeakCollectionsBuiltinsAssembler,
                TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver),
            ),
            key,
            if_found,
            if_not_found,
        ));
        bind_3!(this, if_found);
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, res);
        bind_3!(this, if_not_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_36,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakMapPrototypeGetAssembler) { WeakMapPrototypeGetAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeGetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeGetAssemblerVtable {
            destroy: WeakMapPrototypeGetAssembler::destroy,
            delete: |p0| unsafe {
                WeakMapPrototypeGetAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeHas(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeHasAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3053,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeHas);
        WeakMapPrototypeHasAssembler::generate_weak_map_prototype_has_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeHasAssembler {
    pub unsafe fn generate_weak_map_prototype_has_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2006_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1851_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1224_VALUE.p() }),
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.has".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_weak_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let table = WeakCollectionsBuiltinsAssembler::load_table(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver),
        );
        let index = CodeAssembler::call_builtin::<EphemeronHashTable, UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::WeakMapLookupHashIndex,
            TNode::<Object>::from_t_node_context(context),
            table,
            key,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base.base,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    -1,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_707_VALUE.p() }),
            )),
            return_false,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_37,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakMapPrototypeHasAssembler) { WeakMapPrototypeHasAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeHasAssemblerVtable {
            destroy: WeakMapPrototypeHasAssembler::destroy,
            delete: |p0| unsafe {
                WeakMapPrototypeHasAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    /// Helper that removes the entry with a given key from the backing store
    /// (EphemeronHashTable) of a WeakMap or WeakSet.
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakCollectionDelete(state: *mut CodeAssemblerState) {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        rt::object!(assembler = WeakCollectionDeleteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakCollectionDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3078,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakCollectionDelete);
        WeakCollectionDeleteAssembler::generate_weak_collection_delete_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionDeleteAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakCollectionDeleteAssembler {
    pub unsafe fn generate_weak_collection_delete_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_900_VALUE.p() }),
        );
        let collection = Self::parameter::<JSWeakCollection>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::Collection,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_457_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_719_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_cannot_be_held_weakly = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(
            &raw mut (*this).base.base,
            key,
            if_cannot_be_held_weakly,
        );
        let hash = WeakCollectionsBuiltinsAssembler::get_hash(
            this as *mut WeakCollectionsBuiltinsAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_cannot_be_held_weakly,
        );
        let table =
            WeakCollectionsBuiltinsAssembler::load_table(this as *mut WeakCollectionsBuiltinsAssembler, collection);
        let capacity =
            WeakCollectionsBuiltinsAssembler::load_table_capacity(this as *mut WeakCollectionsBuiltinsAssembler, table);
        let key_index = WeakCollectionsBuiltinsAssembler::find_key_index_for_key(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<HeapObject>::from_t_node_ephemeron_hash_table(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        let number_of_elements = WeakCollectionsBuiltinsAssembler::load_number_of_elements(
            this as *mut WeakCollectionsBuiltinsAssembler,
            table,
            -1,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(WeakCollectionsBuiltinsAssembler::should_shrink(
                this as *mut WeakCollectionsBuiltinsAssembler,
                capacity,
                CodeAssembler::change_int32_to_int_ptr(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(number_of_elements),
                ),
            )),
            call_runtime,
            GotoHint::None,
        );
        WeakCollectionsBuiltinsAssembler::remove_entry(
            this as *mut WeakCollectionsBuiltinsAssembler,
            table,
            key_index,
            CodeAssembler::change_int32_to_int_ptr(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(number_of_elements),
            ),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, if_cannot_be_held_weakly);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, call_runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeAssembler::call_runtime_t_node_object::<JSWeakCollection, Smi>(
                &raw mut (*this).base.base.base.base_code_assembler,
                FunctionId::WeakCollectionDelete,
                TNode::<Object>::from_t_node_context(context),
                collection,
                key,
                CodeStubAssembler::smi_tag(&raw mut (*this).base.base.base, hash),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_47,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_COLLECTION_DELETE_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakCollectionDeleteAssembler) { WeakCollectionDeleteAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTION_DELETE_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakCollectionDeleteAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCollectionDeleteAssemblerVtable {
            destroy: WeakCollectionDeleteAssembler::destroy,
            delete: |p0| unsafe {
                WeakCollectionDeleteAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn add_to_ephemeron_hash_table(
        this: *mut Self,
        context: TNode<Context>,
        collection: TNode<JSWeakCollection>,
        key: TNode<HeapObject>,
        value: TNode<UnionHeapNumberBigInt>,
        existing_entry: *const function_89,
    ) {
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_no_hash = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let table = Self::load_table(this, collection);
        let capacity = Self::load_table_capacity(this, table);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_hash =
                TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(Self::get_hash(this, key, if_no_hash), &raw mut (*this).base.base.base_code_assembler)
        );
        let key_index = Self::find_key_index_for_key(
            this,
            TNode::<HeapObject>::from_t_node_ephemeron_hash_table(table),
            TNode::<Object>::from_t_node_heap_object(key),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            capacity,
            if_not_found,
        );
        function_89::call_2(existing_entry, table, Self::value_index_from_key_index(this, key_index), value);
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, if_no_hash);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            var_hash,
            CodeStubAssembler::smi_untag(
                &raw mut (*this).base.base,
                Self::create_identity_hash(this, TNode::<Object>::from_t_node_heap_object(key)),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_not_found);
        bind_2!(this, if_not_found);
        let number_of_deleted = Self::load_number_of_deleted(this, table, 0);
        let number_of_elements = Self::load_number_of_elements(this, table, 1);
        // TODO(pwong): Port HashTable's Rehash() and ensure_capacity() to CSA.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_word32_t(CodeAssembler::word32_or_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node(Self::should_rehash(this, number_of_elements, number_of_deleted)),
                Self::insufficient_capacity_to_add(
                    this,
                    CodeStubAssembler::truncate_int_ptr_to_int32(&raw mut (*this).base.base, capacity),
                    number_of_elements,
                    number_of_deleted,
                ),
            )),
            call_runtime,
            GotoHint::None,
        );
        let insertion_key_index = Self::find_key_index_for_insertion(
            this,
            TNode::<HeapObject>::from_t_node_ephemeron_hash_table(table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            capacity,
        );
        Self::add_entry(
            this,
            table,
            insertion_key_index,
            TNode::<Object>::from_t_node_heap_object(key),
            TNode::<Object>::from_t_node_js_any(value),
            number_of_elements,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, call_runtime);
        CodeAssembler::call_runtime_t_node::<JSWeakCollection, HeapObject, UnionHeapNumberBigInt, Smi, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::WeakCollectionSet,
            TNode::<Object>::from_t_node_context(context),
            collection,
            key,
            value,
            CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
    }
}

impl Generate {
    /// Helper that sets the key and value to the backing store (EphemeronHashTable)
    /// of a WeakMap or WeakSet.
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakCollectionSet(state: *mut CodeAssemblerState) {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        rt::object!(assembler = WeakCollectionSetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakCollectionSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3162,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakCollectionSet);
        WeakCollectionSetAssembler::generate_weak_collection_set_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakCollectionSetAssembler {
    pub unsafe fn generate_weak_collection_set_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1508_VALUE.p() }),
        );
        let collection = Self::parameter::<JSWeakCollection>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Collection,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1839_VALUE.p() }),
        );
        let key = Self::parameter::<HeapObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_872_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_223_VALUE.p() }),
        );
        let store_at_existing_entry = GenerateWeakCollectionSetImplClosure { this_: this };
        {
            rt::temp!(t, function_89);
            function_89::construct::<GenerateWeakCollectionSetImplClosure>(t.p(), store_at_existing_entry);
            WeakCollectionsBuiltinsAssembler::add_to_ephemeron_hash_table(
                this as *mut WeakCollectionsBuiltinsAssembler,
                context,
                collection,
                key,
                value,
                t.live(),
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_weak_collection(collection),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakCollectionSetImplClosure {
    pub this_: *mut WeakCollectionSetAssembler,
}

#[cfg(feature = "builtins")]
impl GenerateWeakCollectionSetImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        value: TNode<UnionHeapNumberBigInt>,
    ) {
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*(*this).this_).base.base.base,
            TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
            entry_start,
            TNode::<Object>::from_t_node_js_any(value),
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
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_21,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_COLLECTION_SET_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakCollectionSetAssembler) { WeakCollectionSetAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_COLLECTION_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakCollectionSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCollectionSetAssemblerVtable {
            destroy: WeakCollectionSetAssembler::destroy,
            delete: |p0| unsafe {
                WeakCollectionSetAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

#[cfg(feature = "builtins")]
impl Call<TNode<EphemeronHashTable>, TNode<IntPtrT>, TNode<UnionHeapNumberBigInt>>
    for GenerateWeakCollectionSetImplClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        value: TNode<UnionHeapNumberBigInt>,
    ) {
        GenerateWeakCollectionSetImplClosure::call(this, table, entry_start, value)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeDeleteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3181,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::WeakMapPrototypeDelete);
        WeakMapPrototypeDeleteAssembler::generate_weak_map_prototype_delete_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeDeleteAssembler {
    pub unsafe fn generate_weak_map_prototype_delete_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1979_VALUE.p() }),
        );
        let mut key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1059_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            function_2::<TNode<BoolT>>::construct::<GenerateWeakMapPrototypeDeleteImplClosure>(
                t.p(),
                GenerateWeakMapPrototypeDeleteImplClosure { this_: this, key: &raw mut key },
            );
            CodeStubAssembler::check_2(
                this as *mut CodeStubAssembler,
                t.live(),
                c"TaggedNotEqual(key, TheHoleConstant())".as_ptr(),
                initializer_list::<PairObjectTNodeStr>::new(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1728_VALUE.p() }),
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::WeakCollectionDelete,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakMapPrototypeDeleteImplClosure {
    pub this_: *mut WeakMapPrototypeDeleteAssembler,
    pub key: *mut TNode<Object>,
}

#[cfg(feature = "builtins")]
impl GenerateWeakMapPrototypeDeleteImplClosure {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::tagged_not_equal(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<UnionObject>::from_t_node_object(*(*this).key),
            TNode::<UnionObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1807_VALUE.p() }),
        )
    }
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeDeleteAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_35,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakMapPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeDeleteAssembler) { WeakMapPrototypeDeleteAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<BoolT>, 0> for GenerateWeakMapPrototypeDeleteImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { GenerateWeakMapPrototypeDeleteImplClosure::call(this) }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeSet(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeSetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3195,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeSet);
        WeakMapPrototypeSetAssembler::generate_weak_map_prototype_set_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeSetAssembler {
    pub unsafe fn generate_weak_map_prototype_set_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1956_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_634_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_837_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1744_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.set".as_ptr(),
        );
        rt::object!(
            throw_invalid_key = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(&raw mut (*this).base.base, key, throw_invalid_key);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeAssembler::call_builtin_t_node_object::<Object, Object, Object, Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::WeakCollectionSet,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                key,
                value,
            ),
        );
        bind_3!(this, throw_invalid_key);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::InvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_19,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakMapPrototypeSetAssembler) { WeakMapPrototypeSetAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_SET_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeSetAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeSetAssemblerVtable {
            destroy: WeakMapPrototypeSetAssembler::destroy,
            delete: |p0| unsafe {
                WeakMapPrototypeSetAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeGetOrInsertAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeGetOrInsert".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3214,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base,
            builtin::WeakMapPrototypeGetOrInsert,
        );
        WeakMapPrototypeGetOrInsertAssembler::generate_weak_map_prototype_get_or_insert_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertAssembler {
    pub unsafe fn generate_weak_map_prototype_get_or_insert_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1145_VALUE.p() }),
        );
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_270_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_495_VALUE.p() }),
        );
        let orig_value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_171_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsert".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_weak_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            throw_invalid_key = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(&raw mut (*this).base.base, key, throw_invalid_key);
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            value = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(orig_value, &raw mut (*this).base.base.base.base_code_assembler)
        );
        let existing_entry = GenerateWeakMapPrototypeGetOrInsertImplClosure { this_: this, value };
        {
            rt::temp!(t, function_89);
            WeakCollectionsBuiltinsAssembler::add_to_ephemeron_hash_table(
                this as *mut WeakCollectionsBuiltinsAssembler,
                context,
                TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver),
                <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                orig_value,
                {
                    function_89::construct::<GenerateWeakMapPrototypeGetOrInsertImplClosure>(t.p(), existing_entry);
                    t.live()
                },
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(value)),
        );
        bind_3!(this, throw_invalid_key);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::InvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakMapPrototypeGetOrInsertImplClosure {
    pub this_: *mut WeakMapPrototypeGetOrInsertAssembler,
    pub value: *mut TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
}

#[cfg(feature = "builtins")]
impl GenerateWeakMapPrototypeGetOrInsertImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        unused_: TNode<UnionHeapNumberBigInt>,
    ) {
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            (*this).value,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base.base.base_code_assembler,
                CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                    &raw mut (*(*this).this_).base.base.base,
                    TNode::<FixedArray>::from_t_node_ephemeron_hash_table(table),
                    entry_start,
                    0,
                    CheckBounds::Always,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
    }
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_18,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const WEAK_MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
        WeakMapPrototypeGetOrInsertAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_OR_INSERT_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapPrototypeGetOrInsertAssemblerVtable {
        destroy: WeakMapPrototypeGetOrInsertAssembler::destroy,
        delete: |p0| unsafe {
            WeakMapPrototypeGetOrInsertAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

#[cfg(feature = "builtins")]
impl Call<TNode<EphemeronHashTable>, TNode<IntPtrT>, TNode<UnionHeapNumberBigInt>>
    for GenerateWeakMapPrototypeGetOrInsertImplClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        unused_: TNode<UnionHeapNumberBigInt>,
    ) {
        GenerateWeakMapPrototypeGetOrInsertImplClosure::call(this, table, entry_start, unused_)
    }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakMapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakMapPrototypeGetOrInsertComputedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakMapPrototypeGetOrInsertComputed".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3243,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base,
            builtin::WeakMapPrototypeGetOrInsertComputed,
        );
        WeakMapPrototypeGetOrInsertComputedAssembler::generate_weak_map_prototype_get_or_insert_computed_impl(
            assembler,
        );
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertComputedAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakMapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn generate_weak_map_prototype_get_or_insert_computed_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1396_VALUE.p() }),
        );
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1357_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_600_VALUE.p() }),
        );
        let callback = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17::Callbackfn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1213_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsertComputed".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_weak_map_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::throw_if_not_callable(
            &raw mut (*this).base.base.base,
            context,
            callback,
            c"WeakMap.prototype.getOrInsertComputed".as_ptr(),
        );
        rt::object!(
            throw_invalid_key = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(&raw mut (*this).base.base, key, throw_invalid_key);
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_found = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let res = WeakCollectionsBuiltinsAssembler::table_get_if_exists(
            this as *mut WeakCollectionsBuiltinsAssembler,
            context,
            receiver,
            WeakCollectionsBuiltinsAssembler::load_table(
                this as *mut WeakCollectionsBuiltinsAssembler,
                TNode::<JSWeakCollection>::from_t_node_js_weak_map(receiver),
            ),
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_found,
            if_not_found,
        );
        bind_3!(this, if_found);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(res),
        );
        bind_3!(this, if_not_found);
        let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_js_any::<Object, Object>(
            &raw mut (*this).base.base.base,
            context,
            callback,
            TNode::<UnionHeapNumberBigInt>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
            key,
        ));
        // NOTE: The WeakMap may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        CodeAssembler::call_builtin_t_node_object::<JSWeakMap, Object, Object, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::WeakCollectionSet,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            value,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base.base_code_assembler, value);
        bind_3!(this, throw_invalid_key);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::InvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_17,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const WEAK_MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
        WeakMapPrototypeGetOrInsertComputedAssembler::destroy(this)
    }
}

#[cfg(feature = "builtins")]
pub static WEAK_MAP_PROTOTYPE_GET_OR_INSERT_COMPUTED_ASSEMBLER_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertComputedAssemblerVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapPrototypeGetOrInsertComputedAssemblerVtable {
        destroy: WeakMapPrototypeGetOrInsertComputedAssembler::destroy,
        delete: |p0| unsafe {
            WeakMapPrototypeGetOrInsertComputedAssembler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        allocate_table: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::allocate_table(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                BaseCollectionsAssemblerVariant::variant(p1),
                rt::same_bytes(p2),
            )
        },
    },
},));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeAdd(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakSetPrototypeAddAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakSetPrototypeAdd".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3277,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakSetPrototypeAdd);
        WeakSetPrototypeAddAssembler::generate_weak_set_prototype_add_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeAddAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakSetPrototypeAddAssembler {
    pub unsafe fn generate_weak_set_prototype_add_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_548_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_346_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1373_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.add".as_ptr(),
        );
        rt::object!(
            throw_invalid_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        BaseCollectionsAssembler::goto_if_cannot_be_held_weakly(&raw mut (*this).base.base, value, throw_invalid_value);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeAssembler::call_builtin_t_node_object::<Object, Object, ReadOnly<True>, Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::WeakCollectionSet,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                value,
                CodeStubAssembler::true_constant(&raw mut (*this).base.base.base),
            ),
        );
        bind_3!(this, throw_invalid_value);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base.base,
            context,
            MessageTemplate::InvalidWeakSetValue,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_38,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakSetPrototypeAddAssembler) { WeakSetPrototypeAddAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_PROTOTYPE_ADD_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeAddAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetPrototypeAddAssemblerVtable {
            destroy: WeakSetPrototypeAddAssembler::destroy,
            delete: |p0| unsafe {
                WeakSetPrototypeAddAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakSetPrototypeDeleteAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakSetPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3295,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::WeakSetPrototypeDelete);
        WeakSetPrototypeDeleteAssembler::generate_weak_set_prototype_delete_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

#[cfg(feature = "builtins")]
impl WeakSetPrototypeDeleteAssembler {
    pub unsafe fn generate_weak_set_prototype_delete_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_984_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_100_VALUE.p() }),
        );
        let mut value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_593_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            function_2::<TNode<BoolT>>::construct::<GenerateWeakSetPrototypeDeleteImplClosure>(
                t.p(),
                GenerateWeakSetPrototypeDeleteImplClosure { this_: this, value: &raw mut value },
            );
            CodeStubAssembler::check_2(
                this as *mut CodeStubAssembler,
                t.live(),
                c"TaggedNotEqual(value, TheHoleConstant())".as_ptr(),
                initializer_list::<PairObjectTNodeStr>::new(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_360_VALUE.p() }),
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::WeakCollectionDelete,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateWeakSetPrototypeDeleteImplClosure {
    pub this_: *mut WeakSetPrototypeDeleteAssembler,
    pub value: *mut TNode<Object>,
}

#[cfg(feature = "builtins")]
impl GenerateWeakSetPrototypeDeleteImplClosure {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::tagged_not_equal(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<UnionObject>::from_t_node_object(*(*this).value),
            TNode::<UnionObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_311_VALUE.p() }),
        )
    }
}

#[cfg(feature = "builtins")]
impl WeakSetPrototypeDeleteAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_39,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

#[cfg(feature = "builtins")]
impl rt::Destroy for WeakSetPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeDeleteAssembler) { WeakSetPrototypeDeleteAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
impl selftest_selection::Call<TNode<BoolT>, 0> for GenerateWeakSetPrototypeDeleteImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { GenerateWeakSetPrototypeDeleteImplClosure::call(this) }
}

impl Generate {
    #[cfg(feature = "builtins")]
    pub unsafe fn WeakSetPrototypeHas(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WeakSetPrototypeHasAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WeakSetPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3309,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::WeakSetPrototypeHas);
        WeakSetPrototypeHasAssembler::generate_weak_set_prototype_has_impl(assembler);
    }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[cfg(feature = "builtins")]
impl WeakSetPrototypeHasAssembler {
    pub unsafe fn generate_weak_set_prototype_has_impl(this: *mut Self) {
        let orig_receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1795_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2014_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_966_VALUE.p() }),
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::from_t_node_js_any(orig_receiver),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.has".as_ptr(),
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_weak_set_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let table = WeakCollectionsBuiltinsAssembler::load_table(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<JSWeakCollection>::from_t_node_js_weak_set(receiver),
        );
        let index = CodeAssembler::call_builtin::<EphemeronHashTable, UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::WeakMapLookupHashIndex,
            TNode::<Object>::from_t_node_context(context),
            table,
            key,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base.base,
                TNode::<UnionObject>::from_t_node_object(index),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    -1,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1081_VALUE.p() }),
            )),
            return_false,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::destroy(this as *mut WeakCollectionsBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_40,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::construct(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WEAK_SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE.0.0.slots as *const rt::Table;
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
    unsafe fn destroy(this: *mut WeakSetPrototypeHasAssembler) { WeakSetPrototypeHasAssembler::destroy(this) }
}

#[cfg(feature = "builtins")]
pub static WEAK_SET_PROTOTYPE_HAS_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeHasAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetPrototypeHasAssemblerVtable {
            destroy: WeakSetPrototypeHasAssembler::destroy,
            delete: |p0| unsafe {
                WeakSetPrototypeHasAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_entries_if_fast_collection_or_iterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::get_entries_if_fast_collection_or_iterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            add_constructor_entries_from_fast_collection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::add_constructor_entries_from_fast_collection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            allocate_table: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::allocate_table(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    BaseCollectionsAssemblerVariant::variant(p1),
                    rt::same_bytes(p2),
                )
            },
        },
    },));
