// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/tnode.h

use crate::src::builtins::copies::src::objects::union::{UnionFunctionTemplateInfo, UnionHoleContext};
use crate::src::codegen::tnode;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::tnode::{
    BoolT, CppHeapPointerHandleT, CppHeapPointerT, ExternalPointerHandleT, ExternalPointerT, Float16RawBitsT, Float32T,
    Float64T, Int16T, Int32T, Int64T, Int8T, IntPtrT, JSDispatchHandleT, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, MachineRepresentationOfExternalReference, MachineRepresentationOf_2,
    MachineRepresentationOf_3, MachineTypeOf, RawPtr, RawPtrT, SandboxedPtrT, Simd128T, TNode, TNodeFixedArray,
    TNodeFixedArrayBase, TNodeJSReceiverTheHole, TNodeJSReceiverTuple2, TrustedPointerHandleT, Uint16T, Uint32T,
    Uint64T, Uint8T, UintPtrT, Word32T, Word64T, WordT,
};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::CodeWrapper;
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::descriptor_array::EnumCache;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TrustedFixedArray, WeakArrayList};
use crate::src::objects::hash_table::{HashTableBase, NameToIndexHashTable, ObjectHashTable};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{PromiseHole, PropertyCellHole, TheHole, UninitializedHole};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collection::{JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction, JSFunctionWithPrototype, JSWrappedFunction};
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSAsyncFromSyncIterator, JSDate, JSMessageObject, JSObject, JSPrimitiveWrapper,
};
use crate::src::objects::js_regexp::JSRegExpResultIndices;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, RegExpBoilerplateDescription,
};
use crate::src::objects::microtask::CallableTask;
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::InterpreterData;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalTwoByteString, SeqOneByteString, SeqTwoByteString, String,
};
use crate::src::objects::struct_::{AccessorPair, ForInEnumeratorHolder};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, MaybeObject, Union, Union3, UnionHeapObject, UnionJSReceiverSymbol, UnionNull, UnionStringArrayList,
};
use crate::src::wasm::wasm_objects::{
    WasmFuncRef, WasmFunctionData, WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmNull,
    WasmTrustedInstanceData,
};

impl MachineTypeOf<BoolT> {
    pub const VALUE: MachineType = BoolT::MACHINE_TYPE;
}

impl MachineTypeOf<CppHeapPointerHandleT> {
    pub const VALUE: MachineType = CppHeapPointerHandleT::MACHINE_TYPE;
}

impl MachineTypeOf<CppHeapPointerT> {
    pub const VALUE: MachineType = CppHeapPointerT::MACHINE_TYPE;
}

impl MachineTypeOf<ExternalPointerHandleT> {
    pub const VALUE: MachineType = ExternalPointerHandleT::MACHINE_TYPE;
}

impl MachineTypeOf<ExternalPointerT> {
    pub const VALUE: MachineType = ExternalPointerT::MACHINE_TYPE;
}

impl MachineTypeOf<Float16RawBitsT> {
    pub const VALUE: MachineType = Float16RawBitsT::MACHINE_TYPE;
}

impl MachineTypeOf<Int16T> {
    pub const VALUE: MachineType = Int16T::MACHINE_TYPE;
}

impl MachineTypeOf<Int32T> {
    pub const VALUE: MachineType = Int32T::MACHINE_TYPE;
}

impl MachineTypeOf<Int64T> {
    pub const VALUE: MachineType = Int64T::MACHINE_TYPE;
}

impl MachineTypeOf<Int8T> {
    pub const VALUE: MachineType = Int8T::MACHINE_TYPE;
}

impl MachineTypeOf<IntPtrT> {
    pub const VALUE: MachineType = IntPtrT::MACHINE_TYPE;
}

impl MachineTypeOf<JSDispatchHandleT> {
    pub const VALUE: MachineType = JSDispatchHandleT::MACHINE_TYPE;
}

impl MachineTypeOf<SandboxedPtrT> {
    pub const VALUE: MachineType = SandboxedPtrT::MACHINE_TYPE;
}

impl MachineTypeOf<Simd128T> {
    pub const VALUE: MachineType = Simd128T::MACHINE_TYPE;
}

impl MachineTypeOf<TrustedPointerHandleT> {
    pub const VALUE: MachineType = TrustedPointerHandleT::MACHINE_TYPE;
}

impl MachineTypeOf<Uint16T> {
    pub const VALUE: MachineType = Uint16T::MACHINE_TYPE;
}

impl MachineTypeOf<Uint32T> {
    pub const VALUE: MachineType = Uint32T::MACHINE_TYPE;
}

impl MachineTypeOf<Uint64T> {
    pub const VALUE: MachineType = Uint64T::MACHINE_TYPE;
}

impl MachineTypeOf<Uint8T> {
    pub const VALUE: MachineType = Uint8T::MACHINE_TYPE;
}

impl MachineTypeOf<UintPtrT> {
    pub const VALUE: MachineType = UintPtrT::MACHINE_TYPE;
}

pub const MACHINE_TYPE_OF_VALUE: MachineType =
    MachineType { representation: MachineRepresentation::TaggedPointer, semantic: MachineSemantic::Any };

pub const MACHINE_TYPE_OF_VALUE_2: MachineType =
    MachineType { representation: MachineRepresentation::TaggedPointer, semantic: MachineSemantic::Any };

pub const MACHINE_TYPE_OF_VALUE_3: MachineType =
    MachineType { representation: MachineRepresentation::Tagged, semantic: MachineSemantic::Any };

impl MachineRepresentationOf_2<Word32T> {
    pub const VALUE: MachineRepresentation = Word32T::MACHINE_REPRESENTATION;
}

impl MachineRepresentationOf_2<WordT> {
    pub const VALUE: MachineRepresentation = WordT::MACHINE_REPRESENTATION;
}

pub const MACHINE_REPRESENTATION_OF_VALUE: MachineRepresentation = MachineRepresentation::Word32;

impl MachineRepresentationOf_3<Float32T> {
    pub const VALUE: MachineRepresentation = MachineRepresentation::Float32;
}

impl MachineRepresentationOf_3<Float64T> {
    pub const VALUE: MachineRepresentation = MachineRepresentation::Float64;
}

pub const MACHINE_REPRESENTATION_OF_VALUE_2: MachineRepresentation = MachineRepresentation::Word16;

impl MachineRepresentationOf_3<SandboxedPtrT> {
    pub const VALUE: MachineRepresentation = MachineRepresentation::SandboxedPointer;
}

impl MachineRepresentationOf_3<Uint8T> {
    pub const VALUE: MachineRepresentation = MachineRepresentation::Word8;
}

impl MachineRepresentationOf<Smi> {
    pub const VALUE: MachineRepresentation = MachineRepresentation::TaggedSigned;
}

pub const PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_ARRAY_LIST: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_BIGINT: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_BYTECODE_ARRAY: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_CODE: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_CONTEXT: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_DESCRIPTOR_ARRAY: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_EXTERNAL_REFERENCE: MachineRepresentation =
    MachineRepresentationOfExternalReference::VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_FLOAT32_T: MachineRepresentation = MachineRepresentationOf_3::<Float32T>::VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T: MachineRepresentation = MachineRepresentationOf_3::<Float64T>::VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_OBJECT: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_MAP: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_NAME: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_SMI: MachineRepresentation = MachineRepresentationOf::<Smi>::VALUE;

pub const PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_JS_ANY_NOT_SMI: MachineRepresentation =
    tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_NULL: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_SMI_UNION: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

pub const PHI_MACHINE_REPRESENTATION_OF_NUMERIC: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

pub const PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT: MachineRepresentation = MACHINE_REPRESENTATION_OF_VALUE_3;

pub const PHI_MACHINE_REPRESENTATION_OF_UNDEFINED: MachineRepresentation = tnode::MACHINE_REPRESENTATION_OF_VALUE_2;

pub const PHI_MACHINE_REPRESENTATION_OF_WORD_T: MachineRepresentation = MachineRepresentationOf_2::<WordT>::VALUE;

impl TNode<ExternalString> {
    #[inline]
    pub unsafe fn from_t_node_external_one_byte_string(other: TNode<ExternalOneByteString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_external_two_byte_string(other: TNode<ExternalTwoByteString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<FixedArray> {
    #[inline]
    pub unsafe fn from_t_node_hash_table_base(other: TNode<HashTableBase>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_name_to_index_hash_table(other: TNode<NameToIndexHashTable>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_object_hash_table(other: TNode<ObjectHashTable>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_string_cache(other: TNode<SmiStringCache>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<HeapObject> {
    #[inline]
    pub unsafe fn from_t_node_accessor_pair(other: TNode<AccessorPair>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_callable_task(other: TNode<CallableTask>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_cell(other: TNode<Cell>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_code_wrapper(other: TNode<CodeWrapper>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_context_cell(other: TNode<ContextCell>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_data_handler(other: TNode<DataHandler>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_double_string_cache(other: TNode<DoubleStringCache>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_enum_cache(other: TNode<EnumCache>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_external_string(other: TNode<ExternalString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_function_template_info(other: TNode<FunctionTemplateInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_jsapi_object_with_embedder_slots(other: TNode<JSAPIObjectWithEmbedderSlots>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_async_from_sync_iterator(other: TNode<JSAsyncFromSyncIterator>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_bound_function(other: TNode<JSBoundFunction>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_date(other: TNode<JSDate>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_map_iterator(other: TNode<JSMapIterator>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_primitive_wrapper(other: TNode<JSPrimitiveWrapper>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_set(other: TNode<JSSet>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_set_iterator(other: TNode<JSSetIterator>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_wrapped_function(other: TNode<JSWrappedFunction>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_module(other: TNode<Module>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_property_descriptor_object(other: TNode<PropertyDescriptorObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_prototype_info(other: TNode<PrototypeInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_regexp_boilerplate_description(other: TNode<RegExpBoilerplateDescription>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_source_text_module(other: TNode<SourceTextModule>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bigint_union_heap_object(other: TNode<UnionJSReceiverSymbol>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bigint_union_heap_object_2(other: TNode<UnionNull>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_union_heap_object(other: TNodeFixedArray) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_union_heap_object_2(
        other: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
    ) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_number_union(other: TNode<Union<HeapNumber, UninitializedHeapNumber>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_func_ref(other: TNode<WasmFuncRef>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_import_data(other: TNode<WasmImportData>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_instance_object(other: TNode<WasmInstanceObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_trusted_instance_data(other: TNode<WasmTrustedInstanceData>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Int32T> {
    #[inline]
    pub unsafe fn from_t_node_int16_t(other: TNode<Int16T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<JSFunction> {
    #[inline]
    pub unsafe fn from_t_node_js_function_with_prototype(other: TNode<JSFunctionWithPrototype>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<JSWeakCollection> {
    #[inline]
    pub unsafe fn from_t_node_js_weak_map(other: TNode<JSWeakMap>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_weak_set(other: TNode<JSWeakSet>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Object> {
    #[inline]
    pub unsafe fn from_t_node_accessor_info(other: TNode<AccessorInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_array_boilerplate_description(other: TNode<ArrayBoilerplateDescription>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_interceptor_info(other: TNode<InterceptorInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_list_format(other: TNode<JSListFormat>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_module_namespace(other: TNode<JSModuleNamespace>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_regexp_result_indices(other: TNode<JSRegExpResultIndices>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_object_boilerplate_description(other: TNode<ObjectBoilerplateDescription>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_trusted_object(other: TNode<TrustedObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uninitialized_heap_number(other: TNode<UninitializedHeapNumber>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_bigint_union_object(other: TNode<UnionFunctionTemplateInfo>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_union_object(other: TNode<Union<FixedArray, ForInEnumeratorHolder>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_fixed_array_base_union(other: TNodeFixedArrayBase) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_heap_object_union_object(other: TNode<Union<HeapObject, TaggedIndex>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_union_object(other: TNode<Union<Smi, Context>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_union_object_2(other: TNode<UnionStringArrayList>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<RawPtrT> {
    #[inline]
    pub unsafe fn from_t_node_uint16_t_raw_ptr(other: TNode<RawPtr<Uint16T>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint64_t_raw_ptr(other: TNode<RawPtr<Uint64T>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uint8_t_raw_ptr(other: TNode<RawPtr<Uint8T>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<String> {
    #[inline]
    pub unsafe fn from_t_node_seq_one_byte_string(other: TNode<SeqOneByteString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_seq_two_byte_string(other: TNode<SeqTwoByteString>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_seq_one_byte_string_union(other: TNode<Union<SeqOneByteString, String>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_seq_two_byte_string_union(other: TNode<Union<SeqTwoByteString, String>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<TrustedObject> {
    #[inline]
    pub unsafe fn from_t_node_interpreter_data(other: TNode<InterpreterData>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_function_data(other: TNode<WasmFunctionData>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_internal_function(other: TNode<WasmInternalFunction>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Uint32T> {
    #[inline]
    pub unsafe fn from_t_node_cpp_heap_pointer_handle_t(other: TNode<CppHeapPointerHandleT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_external_pointer_handle_t(other: TNode<ExternalPointerHandleT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_js_dispatch_handle_t(other: TNode<JSDispatchHandleT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Union<FeedbackVector, Undefined>> {
    #[inline]
    pub unsafe fn from_t_node_undefined_union(other: TNode<Union<Undefined, FeedbackVector>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNodeJSReceiverTuple2 {
    #[inline]
    pub unsafe fn from_t_node_js_receiver_union(other: TNodeJSReceiverTheHole) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<JSAny> {
    #[inline]
    pub unsafe fn from_t_node_null_union_js_any(other: TNode<Union<Null, JSArray>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_undefined_union(other: TNode<Union<Undefined, JSObject>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<MaybeObject> {
    #[inline]
    pub unsafe fn from_t_node_smi_union_maybe_object(other: TNode<UnionHeapObject>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<UnionHeapObject> {
    #[inline]
    pub unsafe fn from_t_node_array_list_read_only(other: TNode<ReadOnly<ArrayList>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_number_dictionary_read_only(other: TNode<ReadOnly<NumberDictionary>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_hash_set_read_only(other: TNode<ReadOnly<OrderedHashSet>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_ordered_name_dictionary_read_only(other: TNode<ReadOnly<OrderedNameDictionary>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_promise_hole(other: TNode<ReadOnly<PromiseHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_property_cell_hole(other: TNode<ReadOnly<PropertyCellHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_scope_info_read_only(other: TNode<ReadOnly<ScopeInfo>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_swiss_name_dictionary_read_only(other: TNode<ReadOnly<SwissNameDictionary>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_uninitialized_hole(other: TNode<ReadOnly<UninitializedHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_wasm_null(other: TNode<ReadOnly<WasmNull>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_weak_array_list(other: TNode<ReadOnly<WeakArrayList>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_the_hole(other: TNode<TheHole>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_context_union(other: TNode<UnionHoleContext>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_t_node_smi_union_smi(other: TNode<Union<Smi, TrustedFixedArray>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Union<TheHole, JSMessageObject>> {
    #[inline]
    pub unsafe fn from_t_node_js_message_object(other: TNode<Union<JSMessageObject, TheHole>>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<Word64T> {
    #[inline]
    pub unsafe fn from_t_node_uint64_t(other: TNode<Uint64T>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}

impl TNode<WordT> {
    #[inline]
    pub unsafe fn from_t_node_sandboxed_ptr_t(other: TNode<SandboxedPtrT>) -> Self {
        Self { node: other.node, _of: std::marker::PhantomData }
    }
}
