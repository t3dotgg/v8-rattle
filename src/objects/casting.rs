// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/casting.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, DirectHandle_Union_JSArrayBuffer_Undefined, Handle, Is, Is_3cd0, Is_41c8,
    Is_51a4, Is_92fa, Is_9328, Is_BytecodeArray_e801, Is_Code_HeapObject_DirectHandle_HeapObject, Is_Code_fc7b,
    Is_Handle_SourceTextModule, Is_HeapObject_Object_DirectHandle_Object, Is_InternalizedString_String_,
    Is_IrRegExpData_RegExpData, Is_JSAny_Object_DirectHandle_Object, Is_JSArrayBuffer_d726,
    Is_JSReceiver_JSAny_DirectHandle_JSAny, Is_JSReceiver_Object_DirectHandle_Object, Is_SourceTextModule_98ce,
    Is_SourceTextModule_Module, Is_c587, Is_e3ce, Is_f7f8, UncheckedCast, UncheckedCast_128,
};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::large_page::{CastTraits_LargePage, LargePage};
use crate::src::heap::mutable_page::{CastTraits_MutablePage, MutablePage};
use crate::src::heap::normal_page::{CastTraits_NormalPage, NormalPage};
use crate::src::heap::read_only_spaces::CastTraits_ReadOnlyPage;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CastTraits_AccessorPair, CastTraits_ArrayBoilerplateDescription, CastTraits_ByteArray,
    CastTraits_ExternalOneByteString, CastTraits_ExternalString, CastTraits_FixedArray, CastTraits_FreeSpace,
    CastTraits_HeapNumber, CastTraits_InternalizedString, CastTraits_JSProxy, CastTraits_Map, CastTraits_Name,
    CastTraits_PrototypeInfo, CastTraits_PrototypeSharedClosureInfo, CastTraits_RegExpDataWrapper,
    CastTraits_ScopeInfo, CastTraits_Script, CastTraits_SeqOneByteString, CastTraits_SlicedString, CastTraits_String_,
    CastTraits_Symbol, CastTraits_ThinString, CastTraits_Tuple2, HeapObject,
};
use crate::src::objects::hole::{Hole, OptimizedOut, TheHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_collection::{JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakMap, JSWeakSet};
use crate::src::objects::js_function::{
    JSBoundFunction, JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction,
};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSDate, JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ObjectBoilerplateDescription, PrototypeSharedClosureInfo,
};
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::map::{CastTraits_ExtendedMap, ExtendedMap, Map};
use crate::src::objects::module::{
    Module, Module_InState_Module_1_2, Module_InState_SourceTextModule_1_2,
    Module_InState_SourceTextModule_1_2_3_5_6_7, Module_InState_SyntheticModule_1_2_3_5_6_7,
    internal_Module_InState_25c13, internal_Module_InState_308b9,
};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{
    CastTraits_3d06, CastTraits_4a19, CastTraits_587c, CastTraits_744c, CastTraits_AtomRegExpData, CastTraits_BigInt,
    CastTraits_Boolean, CastTraits_BytecodeArray, CastTraits_Code, CastTraits_ContextCell, CastTraits_CppGCManagedBase,
    CastTraits_DataHandler, CastTraits_Hole, CastTraits_InstructionStream, CastTraits_InterpreterData,
    CastTraits_IrRegExpData, CastTraits_JSArgumentsObject, CastTraits_JSArray, CastTraits_JSArrayBuffer,
    CastTraits_JSArrayIterator, CastTraits_JSAsyncFunctionObject, CastTraits_JSBoundFunction, CastTraits_JSDate,
    CastTraits_JSFunction, CastTraits_JSGeneratorObject, CastTraits_JSGlobalObject, CastTraits_JSGlobalProxy,
    CastTraits_JSMap, CastTraits_JSMapIterator, CastTraits_JSObject, CastTraits_JSPrimitiveWrapper,
    CastTraits_JSPromise, CastTraits_JSReceiver, CastTraits_JSRegExp, CastTraits_JSSet, CastTraits_JSSetIterator,
    CastTraits_JSTypedArray, CastTraits_JSWeakMap, CastTraits_JSWeakSet, CastTraits_JSWrappedFunction,
    CastTraits_Module, CastTraits_NativeContext, CastTraits_ObjectBoilerplateDescription, CastTraits_OptimizedOut,
    CastTraits_RegExpData, CastTraits_SharedFunctionInfo, CastTraits_SourceTextModule, CastTraits_SyntheticModule,
    CastTraits_TemplateInfo, CastTraits_TheHole, CastTraits_TrustedByteArray, CastTraits_TrustedFixedArray,
    CastTraits_TrustedObject, CastTraits_UncompiledData, CastTraits_UncompiledDataWithPreparseData,
    CastTraits_WasmDispatchTable, CastTraits_WasmExportedFunctionData, CastTraits_WasmFuncRef,
    CastTraits_WasmFunctionData, CastTraits_WasmImportData, CastTraits_WasmInstanceObject, CastTraits_WasmModuleObject,
    CastTraits_WasmNull, CastTraits_WasmObject, CastTraits_WasmTrustedInstanceData, Object,
};
use crate::src::objects::oddball::{
    Boolean, CastTraits_False, CastTraits_Null, CastTraits_Oddball, CastTraits_True, CastTraits_Undefined, False, Null,
    Oddball, True, Undefined,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    InterpreterData, SharedFunctionInfo, SharedFunctionInfoWrapper, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, InternalizedString, SeqOneByteString, SlicedString, String_, ThinString,
};
use crate::src::objects::struct_::{AccessorPair, Tuple2};
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    MakeStrong, ReadOnly, Tagged_5761, Tagged_5b2e, Tagged_6c12, Tagged_ClearedWeakValue, Tagged_HeapObject,
    Tagged_JSPrototype, Tagged_MaybeObject, Tagged_Number, Tagged_Object, Tagged_ReadOnly_ByteArray,
    Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_HeapObject, Tagged_Smi, Tagged_TaggedIndex,
    Tagged_Union_Code_BytecodeArray, Tagged_Union_DependentCode_Map, Tagged_Union_FixedArray_ByteArray,
    Tagged_Union_FixedArray_Weak_ByteArray, Tagged_Union_FixedArray_Weak_FixedArray,
    Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_Smi_FixedArray, Tagged_Union_Smi_TrustedByteArray,
    Tagged_Union_Smi_TrustedFixedArray, Tagged_Union_Smi_TrustedObject, Tagged_Union_Smi_Weak_FixedArray,
    Tagged_Union_SourceTextModule_TheHole, Tagged_Union_Weak_FixedArray_ByteArray, Tagged_Weak_HeapObject, Tagged_d2ec,
    Tagged_e5ba, Weak, internal_Tagged_351e1, internal_Tagged_91371, internal_Tagged_c3d49, internal_Tagged_c7fbf,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::TemplateInfo;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, JSPrimitive, MaybeObject, Union_1fd9, Union_2cbb, Union_BytecodeArray_0e2d,
    Union_Code_BytecodeArray_Undefined, Union_FixedArray_Weak_ByteArray, Union_FixedArray_Weak_FixedArray,
    Union_ReadOnly_FixedArray_ByteArray, Union_ScopeInfo_5fcd, Union_Smi_4234, Union_Smi_ReadOnly_FixedArray,
    Union_Smi_String__ScopeInfo, Union_Smi_Weak_FixedArray, Union_Weak_FixedArray_ByteArray,
    Union_Weak_FixedArray_Weak_ByteArray, internal_Union_3faed, internal_Union_e13b5,
};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::{
    WasmDispatchTable, WasmExportedFunctionData, WasmFuncRef, WasmFunctionData, WasmImportData, WasmInstanceObject,
    WasmModuleObject, WasmNull, WasmObject, WasmTrustedInstanceData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::casting::{
    Is_ByteArray_HeapObject, Is_FixedArray_HeapObject, Is_FixedArray_ReadOnly_HeapObject, Is_FixedArray_Smi,
    Is_FixedArray_Union_Smi_FixedArray,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::objects::tagged::{MakeStrong_Weak_HeapObject, MakeStrong_b80c};

/// CastTraitsImpl<T>::AllowFrom accepts any tagged source and checks membership
/// in T, including reference strength. This is what Is<T> and the Cast family
/// call. Do not specialize for object types; the primary template forwards to
/// CastTraits<T>. Only structural targets (Weak, Union, ClearedWeakValue)
/// specialize it.
///
/// The static source type is kept as narrow as possible: Tagged<Union<...>> of
/// heap objects only derives from Tagged<HeapObject>, so overload resolution
/// picks the HeapObject overload of CastTraits<T>::AllowFrom and skips the Smi
/// check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CastTraitsImpl_c3f95<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type CastTraitsImpl_InState_SourceTextModule_3 =
    internal_CastTraitsImpl_c3f95<internal_Module_InState_25c13<SourceTextModule, 3>>;

pub type CastTraitsImpl_InState_SourceTextModule_1 =
    internal_CastTraitsImpl_c3f95<internal_Module_InState_25c13<SourceTextModule, 1>>;

impl internal_CastTraitsImpl_c3f95<AccessorPair> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_48f54(value: Tagged_Object) -> bool {
        CastTraits_AccessorPair::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ArrayBoilerplateDescription> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_1ccc3(value: Tagged_HeapObject) -> bool {
        CastTraits_ArrayBoilerplateDescription::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<AtomRegExpData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_bb572(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_AtomRegExpData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<BigInt> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_10c65<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_f09a1<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_d1539<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_36add<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_c11c1<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_BigInt::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }
}

impl<T: Copy> internal_CastTraitsImpl_c3f95<T> {
    #[inline]
    pub unsafe fn AllowFrom_Tagged_ClearedWeakValue(value: Tagged_ClearedWeakValue) -> bool {
        // Always weak-tagged, and StrongOf<ClearedWeakValue> is not a strong
        // type.
        false
    }
}

impl internal_CastTraitsImpl_c3f95<BigInt> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_1831f(value: Tagged_Object) -> bool {
        CastTraits_BigInt::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Boolean> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_ae975<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_2edc1<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_5cd49<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_10703<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_69cd1<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Boolean::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_a7463(value: Tagged_Object) -> bool {
        CastTraits_Boolean::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_76c49<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_6df99<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_47357<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a52f7<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_63d0f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_ByteArray::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }
}

impl internal_CastTraitsImpl_c3f95<BytecodeArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_73c53<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_f9b51<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_da28c(value: Tagged_HeapObject) -> bool {
        CastTraits_BytecodeArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_9a677(value: Tagged_Object) -> bool {
        CastTraits_BytecodeArray::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_e584d(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_BytecodeArray::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<Code> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_5f27d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_e9685<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a3b5d<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
    ) -> bool {
        CastTraits_Code::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0be43(value: Tagged_HeapObject) -> bool {
        CastTraits_Code::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_36e21(value: Tagged_Object) -> bool {
        CastTraits_Code::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ContextCell> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_a48a0(value: Tagged_Object) -> bool {
        CastTraits_ContextCell::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<CppGCManaged<NativeModule>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_8e3fd(value: Tagged_HeapObject) -> bool {
        CastTraits_CppGCManagedBase::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<DataHandler> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c9527(value: Tagged_HeapObject) -> bool {
        CastTraits_DataHandler::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ExtendedMap> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3a3ce(value: Tagged_HeapObject) -> bool {
        CastTraits_ExtendedMap::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ExternalOneByteString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3ceb3(value: Tagged_HeapObject) -> bool {
        CastTraits_ExternalOneByteString::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ExternalString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_String__Tagged_String__166_d666c(
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_ExternalString::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<False> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_98778(value: Tagged_HeapObject) -> bool {
        CastTraits_False::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_fbe4b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_8f167<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_0495b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_74669<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_724df<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_FixedArray::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_78922(value: Tagged_Object) -> bool {
        CastTraits_FixedArray::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<FreeSpace> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4939c(value: Tagged_HeapObject) -> bool {
        CastTraits_FreeSpace::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<HeapNumber> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_c8ddb<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_e42f3<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_14f87<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_da3cf<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_d5837<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
        CastTraits_HeapNumber::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a3e1f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_6052a(value: Tagged_HeapObject) -> bool {
        CastTraits_HeapNumber::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_58306(value: Tagged_Object) -> bool {
        CastTraits_HeapNumber::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<HeapObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_0b7d1<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_4fc6d<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_9894d<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_74a01<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_1a5dd<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
        CastTraits_HeapObject::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_c6ab7<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn AllowFrom_FieldType(value: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool {
        CastTraits_HeapObject::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4381f(value: Tagged_HeapObject) -> bool {
        CastTraits_HeapObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_baed3(value: Tagged_Object) -> bool {
        CastTraits_HeapObject::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Smi_Tagged_Smi_166_f4c85(value: Tagged_Smi) -> bool {
        CastTraits_HeapObject::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base))
    }
}

impl internal_CastTraitsImpl_c3f95<Hole> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3bef5(value: Tagged_HeapObject) -> bool {
        CastTraits_Hole::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<InstructionStream> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_7139c(value: Tagged_HeapObject) -> bool {
        CastTraits_InstructionStream::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_3fd05(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_InstructionStream::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<InternalizedString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_91768(value: Tagged_HeapObject) -> bool {
        CastTraits_InternalizedString::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_49f16(value: Tagged_Object) -> bool {
        CastTraits_InternalizedString::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_04b23<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_InternalizedString::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<InterpreterData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d4776(value: Tagged_HeapObject) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_ab2a5(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_a37b(value: Tagged_5761) -> bool {
        CastTraits_InterpreterData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_f3200(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_InterpreterData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<IrRegExpData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_6f969<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_IrRegExpData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSArgumentsObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_95101(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArgumentsObject::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_edf92(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_07abb(value: Tagged_Object) -> bool {
        CastTraits_JSArray::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSArrayBuffer> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d0b78(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArrayBuffer::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_3c6f6(value: Tagged_Object) -> bool {
        CastTraits_JSArrayBuffer::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_JSArrayBuffer_Undefined(value: Tagged_Union_JSArrayBuffer_Undefined) -> bool {
        CastTraits_JSArrayBuffer::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSArrayIterator> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_51d24(value: Tagged_HeapObject) -> bool {
        CastTraits_JSArrayIterator::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSAsyncFunctionObject> {
    #[inline]
    pub unsafe fn AllowFrom_694c(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
        CastTraits_JSAsyncFunctionObject::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSBoundFunction> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_1c866(value: Tagged_Object) -> bool {
        CastTraits_JSBoundFunction::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSDate> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_e0424(value: Tagged_HeapObject) -> bool {
        CastTraits_JSDate::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSFunction> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b3546(value: Tagged_HeapObject) -> bool {
        CastTraits_JSFunction::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_ff935(value: Tagged_Object) -> bool {
        CastTraits_JSFunction::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_fc72(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
        CastTraits_JSFunction::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_JSAny_Tagged_JSAny_166_d5748(
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
    ) -> bool {
        CastTraits_JSFunction::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9cf43(value: Tagged_HeapObject) -> bool {
        CastTraits_3d06::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSGeneratorObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_f16c1(value: Tagged_HeapObject) -> bool {
        CastTraits_JSGeneratorObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_06b59(value: Tagged_Object) -> bool {
        CastTraits_JSGeneratorObject::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_d0b0(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
        CastTraits_JSGeneratorObject::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSGlobalObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5657e(value: Tagged_HeapObject) -> bool {
        CastTraits_JSGlobalObject::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_JSObject(value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> bool {
        CastTraits_JSGlobalObject::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<JSGlobalProxy> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_ed6c2(value: Tagged_HeapObject) -> bool {
        CastTraits_JSGlobalProxy::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSMap> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_903f9(value: Tagged_HeapObject) -> bool {
        CastTraits_JSMap::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSMapIterator> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_7e610(value: Tagged_HeapObject) -> bool {
        CastTraits_JSMapIterator::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b1caa(value: Tagged_HeapObject) -> bool {
        CastTraits_JSObject::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_fa1df(value: Tagged_Object) -> bool {
        CastTraits_JSObject::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSPrimitiveWrapper> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_01805(value: Tagged_HeapObject) -> bool {
        CastTraits_JSPrimitiveWrapper::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSPromise> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_ea755(value: Tagged_Object) -> bool {
        CastTraits_JSPromise::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSProxy> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3cc12(value: Tagged_HeapObject) -> bool {
        CastTraits_JSProxy::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSReceiver> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_1a535<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_77a0d<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_8f6c5<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a705b<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_8ff05<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
        CastTraits_JSReceiver::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_7456f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_JSReceiver::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_e5ccd(value: Tagged_Object) -> bool {
        CastTraits_JSReceiver::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSRegExp> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0183f(value: Tagged_HeapObject) -> bool {
        CastTraits_JSRegExp::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSSet> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9d507(value: Tagged_HeapObject) -> bool {
        CastTraits_JSSet::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSSetIterator> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_8ac17(value: Tagged_HeapObject) -> bool {
        CastTraits_JSSetIterator::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSTypedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5d42b(value: Tagged_HeapObject) -> bool {
        CastTraits_JSTypedArray::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_1d2ff(value: Tagged_Object) -> bool {
        CastTraits_JSTypedArray::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSWeakMap> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b6f17(value: Tagged_HeapObject) -> bool {
        CastTraits_JSWeakMap::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSWeakSet> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_34f8d(value: Tagged_HeapObject) -> bool {
        CastTraits_JSWeakSet::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<JSWrappedFunction> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_b9bc9(value: Tagged_Object) -> bool {
        CastTraits_JSWrappedFunction::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Map> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c802d(value: Tagged_HeapObject) -> bool {
        CastTraits_Map::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_3aa08(value: Tagged_Object) -> bool {
        CastTraits_Map::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_DependentCode_Map(value: Tagged_Union_DependentCode_Map) -> bool {
        CastTraits_Map::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl<const N: i32> internal_CastTraitsImpl_c3f95<internal_Module_InState_25c13<SourceTextModule, N>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_7576d(
        value: internal_Tagged_c3d49<internal_Module_InState_25c13<Module, N>, Tagged_HeapObject>,
    ) -> bool {
        crate::src::objects::module::CastTraits::<internal_Module_InState_25c13<SourceTextModule, N>>::AllowFrom(value)
    }
}

impl<const N: i32, const M: i32, const K: i32>
    internal_CastTraitsImpl_c3f95<internal_Module_InState_308b9<SourceTextModule, N, M, K>>
{
    #[inline]
    pub unsafe fn AllowFrom_Tagged_SourceTextModule(
        value: internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
    ) -> bool {
        crate::src::objects::module::CastTraits::<internal_Module_InState_308b9<SourceTextModule, N, M, K>>::AllowFrom_Tagged_SourceTextModule(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Module_InState_SourceTextModule_1_2> {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1_2(
        value: internal_Tagged_c3d49<Module_InState_Module_1_2, Tagged_HeapObject>,
    ) -> bool {
        crate::src::objects::module::CastTraits::<Module_InState_SourceTextModule_1_2>::AllowFrom_InState_Module_1_2(
            value,
        )
    }

    #[inline]
    pub unsafe fn AllowFrom_f5f2(
        value: internal_Tagged_c3d49<Module_InState_SourceTextModule_1_2_3_5_6_7, Tagged_HeapObject>,
    ) -> bool {
        crate::src::objects::module::CastTraits::<Module_InState_SourceTextModule_1_2>::AllowFrom_e0af(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Module_InState_SyntheticModule_1_2_3_5_6_7> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Module_Tagged_Module_166_f174c(
        value: internal_Tagged_c3d49<Module, Tagged_HeapObject>,
    ) -> bool {
        crate::src::objects::module::CastTraits::<Module_InState_SyntheticModule_1_2_3_5_6_7>::AllowFrom_Module(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Module> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_67f48(value: Tagged_Object) -> bool {
        CastTraits_Module::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Name> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b0bf0(value: Tagged_HeapObject) -> bool {
        CastTraits_Name::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<NativeContext> {
    #[inline]
    pub unsafe fn AllowFrom_Context(value: internal_Tagged_c3d49<Context, Tagged_HeapObject>) -> bool {
        CastTraits_NativeContext::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_101c8(value: Tagged_HeapObject) -> bool {
        CastTraits_NativeContext::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Null> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_23c7b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_8492d<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_70871<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_d23ff<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_885f1<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Null::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_911d0(value: Tagged_HeapObject) -> bool {
        CastTraits_Null::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_c9cd6(value: Tagged_Object) -> bool {
        CastTraits_Null::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Object> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_0e3db<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_2b9a5<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base.base.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_bfa1b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(value.base.base))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_61b2d<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base.base,
        ))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_c8809<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Object::AllowFrom(Tagged_Object::new_TaggedImpl_1_usize(
            internal_UncheckedCast_T_244_ace17::<T, T>(value).base.base,
        ))
    }
}

impl internal_CastTraitsImpl_c3f95<ObjectBoilerplateDescription> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_65da4(value: Tagged_HeapObject) -> bool {
        CastTraits_ObjectBoilerplateDescription::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Oddball> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_11a7a(value: Tagged_HeapObject) -> bool {
        CastTraits_Oddball::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<OptimizedOut> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_481af(value: Tagged_HeapObject) -> bool {
        CastTraits_OptimizedOut::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<PrototypeInfo> {
    #[inline]
    pub unsafe fn AllowFrom_079e(value: internal_Tagged_351e1<Union_Smi_4234, Tagged_Object>) -> bool {
        CastTraits_PrototypeInfo::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<PrototypeSharedClosureInfo> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_3281d(value: Tagged_Object) -> bool {
        CastTraits_PrototypeSharedClosureInfo::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<ByteArray>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_bc11f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_65c9d<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(value.base.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_50e69<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_56fa7<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a563b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<ByteArray>>::internal_AllowFrom_Tagged_HeapObject_d039b(
            internal_UncheckedCast_T_244_ace17::<T, T>(value).base,
        )
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<FixedArray>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_b9135<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_a8545<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(value.base.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_ba257<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_4ce57<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_388b3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<FixedArray>>::internal_AllowFrom_Tagged_HeapObject_24d74(
            internal_UncheckedCast_T_244_ace17::<T, T>(value).base,
        )
    }
}

impl internal_CastTraitsImpl_c3f95<ReadOnly<HeapObject>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_93687<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_3abff<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(value.base.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_77871<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(value.base)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_62a53<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_c6145<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits::<ReadOnly<HeapObject>>::internal_AllowFrom_Tagged_HeapObject_b1059(
            internal_UncheckedCast_T_244_ace17::<T, T>(value).base,
        )
    }
}

impl internal_CastTraitsImpl_c3f95<RegExpData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0b149(value: Tagged_HeapObject) -> bool {
        CastTraits_RegExpData::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_8153f(value: Tagged_Object) -> bool {
        CastTraits_RegExpData::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_70477(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_RegExpData::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<RegExpDataWrapper> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_a3d9e(value: Tagged_HeapObject) -> bool {
        CastTraits_RegExpDataWrapper::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ScopeInfo> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_924df(value: Tagged_HeapObject) -> bool {
        CastTraits_ScopeInfo::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_168ea(value: Tagged_Object) -> bool {
        CastTraits_ScopeInfo::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_b8ec(value: internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject>) -> bool {
        CastTraits_ScopeInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_String__ScopeInfo(
        value: internal_Tagged_351e1<Union_Smi_String__ScopeInfo, Tagged_Object>,
    ) -> bool {
        CastTraits_ScopeInfo::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<Script> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d2e69(value: Tagged_HeapObject) -> bool {
        CastTraits_Script::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_22926(value: Tagged_Object) -> bool {
        CastTraits_Script::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<SeqOneByteString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c4aa1(value: Tagged_HeapObject) -> bool {
        CastTraits_SeqOneByteString::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_String__Tagged_String__166_3dc21(
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_SeqOneByteString::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<SharedFunctionInfo> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_75a89(value: Tagged_HeapObject) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_ea414(value: Tagged_Object) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_SharedFunctionInfo(
        value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_40b7(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_JSAny_Tagged_JSAny_166_36f97(
        value: internal_Tagged_351e1<JSAny, Tagged_Object>,
    ) -> bool {
        CastTraits_SharedFunctionInfo::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<SlicedString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_f864a(value: Tagged_Object) -> bool {
        CastTraits_SlicedString::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Smi> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_215e9<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Smi::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_00f19<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Smi::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_bb9b3<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Smi::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_d4a49<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.base.internal_IsSmi_const_be119()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_ab5e5<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
        CastTraits_Smi::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_d94a1<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        // A weak-tagged word is never Smi-tagged, so no strength check needed.
        value.base.IsSmi()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_d1b88(value: Tagged_Object) -> bool {
        CastTraits_Smi::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<SourceTextModule> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_807d2(value: Tagged_HeapObject) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_SourceTextModule_TheHole(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_2ffa9<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_SourceTextModule::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<String_> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_e4c7f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_80009<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_cde35<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_e1e5b<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_fec51<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_String_::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_42e69(value: Tagged_HeapObject) -> bool {
        CastTraits_String_::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_532ea(value: Tagged_Object) -> bool {
        CastTraits_String_::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<Symbol> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_e026f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_05851<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_84419<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_9ebbf<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_f35fb<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d7fc4(value: Tagged_HeapObject) -> bool {
        CastTraits_Symbol::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_e60e2(value: Tagged_Object) -> bool {
        CastTraits_Symbol::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<SyntheticModule> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Module_Tagged_Module_166_f090c(
        value: internal_Tagged_c3d49<Module, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_SyntheticModule::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<TemplateInfo> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_ee13f(value: Tagged_HeapObject) -> bool {
        CastTraits_TemplateInfo::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<TheHole> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_238bb(value: Tagged_HeapObject) -> bool {
        CastTraits_TheHole::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<ThinString> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_41895(value: Tagged_HeapObject) -> bool {
        CastTraits_ThinString::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_String__Tagged_String__166_88314(
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_ThinString::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<True> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c33c4(value: Tagged_HeapObject) -> bool {
        CastTraits_True::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<TrustedByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_c2952(value: Tagged_Object) -> bool {
        CastTraits_TrustedByteArray::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedByteArray(value: Tagged_Union_Smi_TrustedByteArray) -> bool {
        CastTraits_TrustedByteArray::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_554eb<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_TrustedByteArray::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<TrustedFixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_f1ce9(value: Tagged_Object) -> bool {
        CastTraits_TrustedFixedArray::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedFixedArray(value: Tagged_Union_Smi_TrustedFixedArray) -> bool {
        CastTraits_TrustedFixedArray::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<TrustedObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_65d58(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_TrustedObject::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<Tuple2> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_10b1e(value: Tagged_HeapObject) -> bool {
        CastTraits_Tuple2::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_f3a1c(value: Tagged_Object) -> bool {
        CastTraits_Tuple2::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<UncompiledData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_ab8a6(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_UncompiledData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<UncompiledDataWithPreparseData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_4afcd(
        value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_UncompiledDataWithPreparseData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_a4ad3(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_UncompiledDataWithPreparseData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<UncompiledDataWithPreparseDataAndJob> {
    #[inline]
    pub unsafe fn internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_2c679(
        value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_4a19::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_e5cb(value: Tagged_e5ba) -> bool { CastTraits_4a19::AllowFrom(value.base) }
}

impl internal_CastTraitsImpl_c3f95<UncompiledDataWithoutPreparseData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_b2d18(
        value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_744c::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<UncompiledDataWithoutPreparseDataWithJob> {
    #[inline]
    pub unsafe fn internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_91bfa(
        value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_587c::AllowFrom(value.base)
    }

    #[inline]
    pub unsafe fn AllowFrom_37c1(value: Tagged_e5ba) -> bool { CastTraits_587c::AllowFrom(value.base) }
}

impl internal_CastTraitsImpl_c3f95<Undefined> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_b7917<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_41273<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value.base.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_31b85<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_7415f<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(
            internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, V>(value).base,
        )
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_641ad<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        // U is maybe-weak: Weak<X> or a Union with a weak member (e.g.
        // MaybeWeak<X>, MaybeObject). T, on the other hand, is a strong target,
        // so a weak reference is never a T.
        if !value.base.base.IsStrongOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // Re-type the now strong value as StrongOf<U>, e.g.
        // Union<A, Weak<B>> -> Union<A, B>. This keeps B even though a strong B
        // cannot occur, but the Tagged base class (and thus the selected
        // overload) is the same as for Union<A>.
        // TODO(jgruber): Filter Weak members out of the Union instead of keeping
        // their strong counterparts.
        // The bits are already strong; do not use MakeStrong, whose tag masking
        // clobbers Smi payload bit 1 under 31-bit Smi tagging.
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(internal_UncheckedCast_T_244_ace17::<T, T>(value).base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d8e6b(value: Tagged_HeapObject) -> bool {
        CastTraits_Undefined::AllowFrom_Tagged_HeapObject(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_efdfe(value: Tagged_Object) -> bool {
        CastTraits_Undefined::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmDispatchTable> {
    #[inline]
    pub unsafe fn AllowFrom_WasmDispatchTable(
        value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_WasmDispatchTable::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmExportedFunctionData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_166_2ffd1<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        CastTraits_WasmExportedFunctionData::AllowFrom_Tagged_HeapObject(value.base)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_0982a(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_WasmExportedFunctionData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmFuncRef> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_4123d(value: Tagged_Object) -> bool {
        CastTraits_WasmFuncRef::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmFunctionData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_023c9(
        value: Tagged_Union_Smi_TrustedObject,
    ) -> bool {
        CastTraits_WasmFunctionData::AllowFrom(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmImportData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_dd81f(value: Tagged_Object) -> bool {
        CastTraits_WasmImportData::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_c52d2(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_WasmImportData::AllowFrom_Tagged_HeapObject(value.base)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmInstanceObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_6a5ec(value: Tagged_Object) -> bool {
        CastTraits_WasmInstanceObject::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmModuleObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_166_6f085(value: Tagged_Object) -> bool {
        CastTraits_WasmModuleObject::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmNull> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_34530(value: Tagged_HeapObject) -> bool {
        CastTraits_WasmNull::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_745b0(value: Tagged_HeapObject) -> bool {
        CastTraits_WasmObject::AllowFrom(value)
    }
}

impl internal_CastTraitsImpl_c3f95<WasmTrustedInstanceData> {
    #[inline]
    pub unsafe fn internal_AllowFrom_HeapObject_Tagged_HeapObject_166_cead0(value: Tagged_HeapObject) -> bool {
        CastTraits_WasmTrustedInstanceData::AllowFrom(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_6d11e(
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) -> bool {
        CastTraits_WasmTrustedInstanceData::AllowFrom(value.base)
    }
}

/// `Is<T>(value)` checks membership in T, including reference strength.
#[inline]
pub unsafe fn Is_AccessorPair_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<AccessorPair>::internal_AllowFrom_Object_Tagged_Object_166_48f54(value)
}

#[inline]
pub unsafe fn Is_4178(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ArrayBoilerplateDescription>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_1ccc3(value)
}

#[inline]
pub unsafe fn Is_AtomRegExpData_TrustedObject(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<AtomRegExpData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_bb572(
        value,
    )
}

#[inline]
pub unsafe fn internal_Is_T_202_522f5<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_T_166_10c65::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_Tagged_ClearedWeakValue_202_846eb<T: Copy>(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_c3f95::<T>::AllowFrom_Tagged_ClearedWeakValue(value)
}

#[inline]
pub unsafe fn Is_BigInt_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_Object_Tagged_Object_166_1831f(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_fbcb1<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_T_166_f09a1::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_8a7ad<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_T_166_d1539::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_1332f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_T_166_36add::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d5317<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<BigInt>::internal_AllowFrom_T_166_c11c1::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_50f09<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_T_166_ae975::<U>(value)
}

#[inline]
pub unsafe fn Is_Boolean_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_Object_Tagged_Object_166_a7463(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d57ad<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_T_166_2edc1::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_cb2a3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_T_166_5cd49::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4121f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_T_166_10703::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_59043<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Boolean>::internal_AllowFrom_T_166_69cd1::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_f305f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_T_166_76c49::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_14885<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_T_166_6df99::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e23b9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_T_166_47357::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_98d49<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_T_166_a52f7::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_166af<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<ByteArray>::internal_AllowFrom_T_166_63d0f::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_26b05<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<BytecodeArray>::internal_AllowFrom_T_166_73c53::<U>(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BytecodeArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_da28c(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<BytecodeArray>::internal_AllowFrom_Object_Tagged_Object_166_9a677(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_da579<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<BytecodeArray>::internal_AllowFrom_T_166_f9b51::<U>(value)
}

#[inline]
pub unsafe fn Is_BytecodeArray_5092(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<BytecodeArray>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_e584d(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_3c9e7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    CastTraitsImpl_ClearedWeakValue::internal_AllowFrom_T_630_ed63d::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_493b1<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    CastTraitsImpl_ClearedWeakValue::internal_AllowFrom_T_630_42bfb::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4496b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    CastTraitsImpl_ClearedWeakValue::internal_AllowFrom_T_630_9863d::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e4995<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    CastTraitsImpl_ClearedWeakValue::internal_AllowFrom_T_630_a7e85::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_2c4bb<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    CastTraitsImpl_ClearedWeakValue::internal_AllowFrom_T_630_68eaf::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_6239f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Code>::internal_AllowFrom_T_166_5f27d::<U>(value)
}

#[inline]
pub unsafe fn Is_Code_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Code>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0be43(value)
}

#[inline]
pub unsafe fn Is_Code_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Code>::internal_AllowFrom_Object_Tagged_Object_166_36e21(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_bf60f<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Code>::internal_AllowFrom_T_166_e9685::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_b07f3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Code>::internal_AllowFrom_T_166_a3b5d::<T>(value)
}

#[inline]
pub unsafe fn Is_ContextCell_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ContextCell>::internal_AllowFrom_Object_Tagged_Object_166_a48a0(value)
}

#[inline]
pub unsafe fn Is_b868(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<CppGCManaged<NativeModule>>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_8e3fd(value)
}

#[inline]
pub unsafe fn Is_DataHandler_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<DataHandler>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c9527(value)
}

#[inline]
pub unsafe fn Is_ExtendedMap_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ExtendedMap>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3a3ce(value)
}

#[inline]
pub unsafe fn Is_ExternalOneByteString_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ExternalOneByteString>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3ceb3(
        value,
    )
}

#[inline]
pub unsafe fn Is_ExternalString_String_(value: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ExternalString>::internal_AllowFrom_String__Tagged_String__166_d666c(value)
}

#[inline]
pub unsafe fn Is_False_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<False>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_98778(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_fc17d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_T_166_fbe4b::<U>(value)
}

#[inline]
pub unsafe fn Is_FixedArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_Object_Tagged_Object_166_78922(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_04cbd<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_T_166_8f167::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_7a517<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_T_166_0495b::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d0317<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_T_166_74669::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4e903<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<FixedArray>::internal_AllowFrom_T_166_724df::<T>(value)
}

#[inline]
pub unsafe fn Is_FreeSpace_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<FreeSpace>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4939c(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_7a345<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_c8ddb::<U>(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_6052a(value)
}

#[inline]
pub unsafe fn Is_HeapNumber_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_Object_Tagged_Object_166_58306(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_23d8b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_e42f3::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_2535b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_14f87::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_91bfb<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_da3cf::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e5513<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_d5837::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_20b67<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapNumber>::internal_AllowFrom_T_166_a3e1f::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_905e7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_0b7d1::<U>(value)
}

#[inline]
pub unsafe fn Is_HeapObject_FieldType(value: internal_Tagged_c3d49<FieldType, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::AllowFrom_FieldType(value)
}

#[inline]
pub unsafe fn Is_HeapObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_4381f(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_Object_Tagged_Object_166_baed3(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_54201<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_4fc6d::<T>(value)
}

#[inline]
pub unsafe fn Is_HeapObject_Smi(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_Smi_Tagged_Smi_166_f4c85(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_8f3e1<U: Copy>(value: internal_Tagged_351e1<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_9894d::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_51d3d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_74a01::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_aa0d9<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_1a5dd::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e9cd9<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<HeapObject>::internal_AllowFrom_T_166_c6ab7::<T>(value)
}

#[inline]
pub unsafe fn Is_Hole_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Hole>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3bef5(value)
}

#[inline]
pub unsafe fn Is_InstructionStream_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<InstructionStream>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_7139c(value)
}

#[inline]
pub unsafe fn Is_InstructionStream_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<InstructionStream>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_3fd05(
        value,
    )
}

#[inline]
pub unsafe fn Is_InternalizedString_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<InternalizedString>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_91768(
        value,
    )
}

#[inline]
pub unsafe fn internal_Is_T_202_cc3fb<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<InternalizedString>::internal_AllowFrom_T_166_04b23::<U>(value)
}

#[inline]
pub unsafe fn Is_InternalizedString_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<InternalizedString>::internal_AllowFrom_Object_Tagged_Object_166_49f16(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<InterpreterData>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d4776(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_TrustedObject(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<InterpreterData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_ab2a5(
        value,
    )
}

#[inline]
pub unsafe fn Is_InterpreterData_3e3c(value: Tagged_5761) -> bool {
    internal_CastTraitsImpl_c3f95::<InterpreterData>::AllowFrom_a37b(value)
}

#[inline]
pub unsafe fn Is_InterpreterData_ad4c(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<InterpreterData>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_f3200(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_c758d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<IrRegExpData>::internal_AllowFrom_T_166_6f969::<U>(value)
}

#[inline]
pub unsafe fn Is_JSArgumentsObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArgumentsObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_95101(value)
}

#[inline]
pub unsafe fn Is_JSArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_edf92(value)
}

#[inline]
pub unsafe fn Is_JSArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArray>::internal_AllowFrom_Object_Tagged_Object_166_07abb(value)
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArrayBuffer>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d0b78(value)
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArrayBuffer>::internal_AllowFrom_Object_Tagged_Object_166_3c6f6(value)
}

#[inline]
pub unsafe fn Is_JSArrayBuffer_064c(value: Tagged_Union_JSArrayBuffer_Undefined) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArrayBuffer>::AllowFrom_Union_JSArrayBuffer_Undefined(value)
}

#[inline]
pub unsafe fn Is_JSArrayIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSArrayIterator>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_51d24(value)
}

#[inline]
pub unsafe fn Is_3496(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSAsyncFunctionObject>::AllowFrom_694c(value)
}

#[inline]
pub unsafe fn Is_JSBoundFunction_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSBoundFunction>::internal_AllowFrom_Object_Tagged_Object_166_1c866(value)
}

#[inline]
pub unsafe fn Is_JSDate_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSDate>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_e0424(value)
}

#[inline]
pub unsafe fn Is_JSFunction_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSFunction>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b3546(value)
}

#[inline]
pub unsafe fn Is_JSFunction_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSFunction>::internal_AllowFrom_Object_Tagged_Object_166_ff935(value)
}

#[inline]
pub unsafe fn Is_JSFunction_41ff(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSFunction>::AllowFrom_fc72(value)
}

#[inline]
pub unsafe fn Is_JSFunction_JSAny(value: internal_Tagged_351e1<JSAny, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSFunction>::internal_AllowFrom_JSAny_Tagged_JSAny_166_d5748(value)
}

#[inline]
pub unsafe fn Is_9aa9(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSFunctionOrBoundFunctionOrWrappedFunction>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9cf43(value)
}

#[inline]
pub unsafe fn Is_JSGeneratorObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGeneratorObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_f16c1(value)
}

#[inline]
pub unsafe fn Is_JSGeneratorObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGeneratorObject>::internal_AllowFrom_Object_Tagged_Object_166_06b59(value)
}

#[inline]
pub unsafe fn Is_6849(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGeneratorObject>::AllowFrom_d0b0(value)
}

#[inline]
pub unsafe fn Is_JSGlobalObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGlobalObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5657e(value)
}

#[inline]
pub unsafe fn Is_JSGlobalObject_JSObject(value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGlobalObject>::AllowFrom_JSObject(value)
}

#[inline]
pub unsafe fn Is_JSGlobalProxy_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSGlobalProxy>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_ed6c2(value)
}

#[inline]
pub unsafe fn Is_JSMap_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSMap>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_903f9(value)
}

#[inline]
pub unsafe fn Is_JSMapIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSMapIterator>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_7e610(value)
}

#[inline]
pub unsafe fn Is_JSObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b1caa(value)
}

#[inline]
pub unsafe fn Is_JSObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSObject>::internal_AllowFrom_Object_Tagged_Object_166_fa1df(value)
}

#[inline]
pub unsafe fn Is_JSPrimitiveWrapper_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSPrimitiveWrapper>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_01805(
        value,
    )
}

#[inline]
pub unsafe fn Is_JSPromise_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSPromise>::internal_AllowFrom_Object_Tagged_Object_166_ea755(value)
}

#[inline]
pub unsafe fn Is_JSProxy_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSProxy>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_3cc12(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_255f7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_1a535::<U>(value)
}

#[inline]
pub unsafe fn Is_JSReceiver_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_Object_Tagged_Object_166_e5ccd(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_367db<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_77a0d::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_c682b<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_8f6c5::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_34f49<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_a705b::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_fcde9<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_8ff05::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_5731d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<JSReceiver>::internal_AllowFrom_T_166_7456f::<T>(value)
}

#[inline]
pub unsafe fn Is_JSRegExp_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSRegExp>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0183f(value)
}

#[inline]
pub unsafe fn Is_JSSet_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSSet>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_9d507(value)
}

#[inline]
pub unsafe fn Is_JSSetIterator_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSSetIterator>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_8ac17(value)
}

#[inline]
pub unsafe fn Is_JSTypedArray_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSTypedArray>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_5d42b(value)
}

#[inline]
pub unsafe fn Is_JSTypedArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSTypedArray>::internal_AllowFrom_Object_Tagged_Object_166_1d2ff(value)
}

#[inline]
pub unsafe fn Is_JSWeakMap_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSWeakMap>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b6f17(value)
}

#[inline]
pub unsafe fn Is_JSWeakSet_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<JSWeakSet>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_34f8d(value)
}

#[inline]
pub unsafe fn Is_JSWrappedFunction_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<JSWrappedFunction>::internal_AllowFrom_Object_Tagged_Object_166_b9bc9(value)
}

#[inline]
pub unsafe fn Is_Map_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Map>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c802d(value)
}

#[inline]
pub unsafe fn Is_Map_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Map>::internal_AllowFrom_Object_Tagged_Object_166_3aa08(value)
}

#[inline]
pub unsafe fn Is_Map_Union_DependentCode_Map(value: Tagged_Union_DependentCode_Map) -> bool {
    internal_CastTraitsImpl_c3f95::<Map>::AllowFrom_Union_DependentCode_Map(value)
}

#[inline]
pub unsafe fn Is_Module_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Module>::internal_AllowFrom_Object_Tagged_Object_166_67f48(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_0c9a1<const N: i32>(
    value: internal_Tagged_c3d49<internal_Module_InState_25c13<Module, N>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<internal_Module_InState_25c13<SourceTextModule, N>>::internal_AllowFrom_T_166_7576d(
        value,
    )
}

#[inline]
pub unsafe fn Is_Tagged_SourceTextModule<const N: i32, const M: i32, const K: i32>(
    value: internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<internal_Module_InState_308b9<SourceTextModule, N, M, K>>::AllowFrom_Tagged_SourceTextModule(value)
}

#[inline]
pub unsafe fn Is_fbff(value: internal_Tagged_c3d49<Module_InState_Module_1_2, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Module_InState_SourceTextModule_1_2>::AllowFrom_InState_Module_1_2(value)
}

#[inline]
pub unsafe fn Is_839f(
    value: internal_Tagged_c3d49<Module_InState_SourceTextModule_1_2_3_5_6_7, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Module_InState_SourceTextModule_1_2>::AllowFrom_f5f2(value)
}

#[inline]
pub unsafe fn Is_5ed9(value: internal_Tagged_c3d49<Module, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Module_InState_SyntheticModule_1_2_3_5_6_7>::internal_AllowFrom_Module_Tagged_Module_166_f174c(value)
}

#[inline]
pub unsafe fn Is_Name_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Name>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_b0bf0(value)
}

#[inline]
pub unsafe fn Is_NativeContext_Context(value: internal_Tagged_c3d49<Context, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<NativeContext>::AllowFrom_Context(value)
}

#[inline]
pub unsafe fn Is_NativeContext_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<NativeContext>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_101c8(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_b00c5<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_T_166_23c7b::<U>(value)
}

#[inline]
pub unsafe fn Is_Null_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_911d0(value)
}

#[inline]
pub unsafe fn Is_Null_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_Object_Tagged_Object_166_c9cd6(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_2be79<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_T_166_8492d::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_b8025<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_T_166_70871::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_3efc9<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_T_166_d23ff::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_57d4d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Null>::internal_AllowFrom_T_166_885f1::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_8198b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_T_166_0e3db::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_7043d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_T_166_2b9a5::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_2a0eb<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_T_166_bfa1b::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_545f3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_T_166_61b2d::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ac43b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Object>::internal_AllowFrom_T_166_c8809::<T>(value)
}

#[inline]
pub unsafe fn Is_674a(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ObjectBoilerplateDescription>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_65da4(value)
}

#[inline]
pub unsafe fn Is_Oddball_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Oddball>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_11a7a(value)
}

#[inline]
pub unsafe fn Is_OptimizedOut_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<OptimizedOut>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_481af(value)
}

#[inline]
pub unsafe fn Is_PrototypeInfo_161b(value: internal_Tagged_351e1<Union_Smi_4234, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<PrototypeInfo>::AllowFrom_079e(value)
}

#[inline]
pub unsafe fn Is_1e39(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<PrototypeSharedClosureInfo>::internal_AllowFrom_Object_Tagged_Object_166_3281d(
        value,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_7ff09<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_T_166_bc11f::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_4eb81<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_T_166_65c9d::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_b0bd7<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_T_166_50e69::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_a18ad<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_T_166_56fa7::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_b5125<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<ByteArray>>::internal_AllowFrom_T_166_a563b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_ca9a5<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_T_166_b9135::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_e948b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_T_166_a8545::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_3d5b5<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_T_166_ba257::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_d4289<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_T_166_4ce57::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_35a7b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<FixedArray>>::internal_AllowFrom_T_166_388b3::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_5dad1<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_T_166_93687::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_8ce0b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_T_166_3abff::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_c2a47<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_T_166_77871::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_68213<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_T_166_62a53::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_7a1c3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<ReadOnly<HeapObject>>::internal_AllowFrom_T_166_c6145::<T>(value)
}

#[inline]
pub unsafe fn Is_RegExpData_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<RegExpData>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_0b149(value)
}

#[inline]
pub unsafe fn Is_RegExpData_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<RegExpData>::internal_AllowFrom_Object_Tagged_Object_166_8153f(value)
}

#[inline]
pub unsafe fn Is_RegExpData_TrustedObject(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<RegExpData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_70477(value)
}

#[inline]
pub unsafe fn Is_RegExpDataWrapper_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<RegExpDataWrapper>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_a3d9e(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ScopeInfo>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_924df(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<ScopeInfo>::internal_AllowFrom_Object_Tagged_Object_166_168ea(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_f053(value: internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ScopeInfo>::AllowFrom_b8ec(value)
}

#[inline]
pub unsafe fn Is_ScopeInfo_2602(value: internal_Tagged_351e1<Union_Smi_String__ScopeInfo, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<ScopeInfo>::AllowFrom_Union_Smi_String__ScopeInfo(value)
}

#[inline]
pub unsafe fn Is_Script_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Script>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d2e69(value)
}

#[inline]
pub unsafe fn Is_Script_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Script>::internal_AllowFrom_Object_Tagged_Object_166_22926(value)
}

#[inline]
pub unsafe fn Is_SeqOneByteString_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<SeqOneByteString>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c4aa1(value)
}

#[inline]
pub unsafe fn Is_SeqOneByteString_String_(value: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<SeqOneByteString>::internal_AllowFrom_String__Tagged_String__166_3dc21(value)
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<SharedFunctionInfo>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_75a89(
        value,
    )
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<SharedFunctionInfo>::internal_AllowFrom_Object_Tagged_Object_166_ea414(value)
}

#[inline]
pub unsafe fn Is_1cb5(value: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<SharedFunctionInfo>::AllowFrom_SharedFunctionInfo(value)
}

#[inline]
pub unsafe fn Is_7cd4(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<SharedFunctionInfo>::AllowFrom_40b7(value)
}

#[inline]
pub unsafe fn Is_SharedFunctionInfo_JSAny(value: internal_Tagged_351e1<JSAny, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<SharedFunctionInfo>::internal_AllowFrom_JSAny_Tagged_JSAny_166_36f97(value)
}

#[inline]
pub unsafe fn Is_SlicedString_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<SlicedString>::internal_AllowFrom_Object_Tagged_Object_166_f864a(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_955e1<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_215e9::<U>(value)
}

#[inline]
pub unsafe fn Is_Smi_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_Object_Tagged_Object_166_d1b88(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_b1bb1<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_00f19::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_055fd<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_bb9b3::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_22d3d<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_d4a49::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e82f9<U: Copy>(value: internal_Tagged_351e1<U, Tagged_Object>) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_ab5e5::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_de557<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Smi>::internal_AllowFrom_T_166_d94a1::<T>(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<SourceTextModule>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_807d2(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4531b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<SourceTextModule>::internal_AllowFrom_T_166_2ffa9::<U>(value)
}

#[inline]
pub unsafe fn Is_SourceTextModule_a29c(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
    internal_CastTraitsImpl_c3f95::<SourceTextModule>::AllowFrom_Union_SourceTextModule_TheHole(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_8a1df<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_T_166_e4c7f::<U>(value)
}

#[inline]
pub unsafe fn Is_String__HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_42e69(value)
}

#[inline]
pub unsafe fn Is_String__Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_Object_Tagged_Object_166_532ea(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_1a6cb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_T_166_80009::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4118d<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_T_166_cde35::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_a8dfb<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_T_166_e1e5b::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_bdd53<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<String_>::internal_AllowFrom_T_166_fec51::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_c8723<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_T_166_e026f::<U>(value)
}

#[inline]
pub unsafe fn Is_Symbol_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d7fc4(value)
}

#[inline]
pub unsafe fn Is_Symbol_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_Object_Tagged_Object_166_e60e2(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_765f9<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_T_166_05851::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_fd055<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_T_166_84419::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e8f0d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_T_166_9ebbf::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e222f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Symbol>::internal_AllowFrom_T_166_f35fb::<T>(value)
}

#[inline]
pub unsafe fn Is_SyntheticModule_Module(value: internal_Tagged_c3d49<Module, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<SyntheticModule>::internal_AllowFrom_Module_Tagged_Module_166_f090c(value)
}

#[inline]
pub unsafe fn Is_TemplateInfo_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<TemplateInfo>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_ee13f(value)
}

#[inline]
pub unsafe fn Is_TheHole_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<TheHole>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_238bb(value)
}

#[inline]
pub unsafe fn Is_ThinString_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<ThinString>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_41895(value)
}

#[inline]
pub unsafe fn Is_ThinString_String_(value: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<ThinString>::internal_AllowFrom_String__Tagged_String__166_88314(value)
}

#[inline]
pub unsafe fn Is_True_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<True>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_c33c4(value)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedByteArray>::internal_AllowFrom_Object_Tagged_Object_166_c2952(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_af04b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedByteArray>::internal_AllowFrom_T_166_554eb::<U>(value)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_5150(value: Tagged_Union_Smi_TrustedByteArray) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedByteArray>::AllowFrom_Union_Smi_TrustedByteArray(value)
}

#[inline]
pub unsafe fn Is_TrustedFixedArray_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedFixedArray>::internal_AllowFrom_Object_Tagged_Object_166_f1ce9(value)
}

#[inline]
pub unsafe fn Is_5d1e(value: Tagged_Union_Smi_TrustedFixedArray) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedFixedArray>::AllowFrom_Union_Smi_TrustedFixedArray(value)
}

#[inline]
pub unsafe fn Is_TrustedObject_8526(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<TrustedObject>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_65d58(value)
}

#[inline]
pub unsafe fn Is_Tuple2_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Tuple2>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_10b1e(value)
}

#[inline]
pub unsafe fn Is_Tuple2_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Tuple2>::internal_AllowFrom_Object_Tagged_Object_166_f3a1c(value)
}

#[inline]
pub unsafe fn Is_UncompiledData_TrustedObject(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_ab8a6(
        value,
    )
}

#[inline]
pub unsafe fn Is_68da(value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithPreparseData>::internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_4afcd(value)
}

#[inline]
pub unsafe fn Is_5996(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithPreparseData>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_a4ad3(value)
}

#[inline]
pub unsafe fn Is_c2a7(value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithPreparseDataAndJob>::internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_2c679(value)
}

#[inline]
pub unsafe fn Is_c8c6(value: Tagged_e5ba) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithPreparseDataAndJob>::AllowFrom_e5cb(value)
}

#[inline]
pub unsafe fn Is_1487(value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithoutPreparseData>::internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_b2d18(value)
}

#[inline]
pub unsafe fn Is_b67b(value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithoutPreparseDataWithJob>::internal_AllowFrom_UncompiledData_Tagged_UncompiledData_166_91bfa(value)
}

#[inline]
pub unsafe fn Is_3051(value: Tagged_e5ba) -> bool {
    internal_CastTraitsImpl_c3f95::<UncompiledDataWithoutPreparseDataWithJob>::AllowFrom_37c1(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ecb0b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_T_166_b7917::<U>(value)
}

#[inline]
pub unsafe fn Is_Undefined_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_d8e6b(value)
}

#[inline]
pub unsafe fn Is_Undefined_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_Object_Tagged_Object_166_efdfe(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_b969f<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_T_166_41273::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_964ed<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_T_166_31b85::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d00d5<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_T_166_7415f::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_1186f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c3f95::<Undefined>::internal_AllowFrom_T_166_641ad::<T>(value)
}

#[inline]
pub unsafe fn Is_0503(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_6e083::<Union_BytecodeArray_0e2d>::AllowFrom_Union_Smi_TrustedObject(value)
}

#[inline]
pub unsafe fn Is_Union_Code_BytecodeArray_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_Union_Code_BytecodeArray::internal_AllowFrom_Object_Tagged_Object_622_5fb4a(value)
}

#[inline]
pub unsafe fn Is_60ef(value: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined, Tagged_HeapObject>) -> bool {
    CastTraitsImpl_Union_Code_BytecodeArray::AllowFrom_83d3(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_1f33f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_T_622_8488f::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_Tagged_ClearedWeakValue_202_58153<T: Copy, U: Copy>(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<T, U>>::internal_AllowFrom_Tagged_ClearedWeakValue_622_0362f(
        value,
    )
}

#[inline]
pub unsafe fn internal_Is_T_202_f9b77<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_T_622_349a5::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_6bc03<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_T_622_fcd3b::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4c0e9<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_T_622_b7c1f::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_36061<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    CastTraitsImpl_Union_FixedArray_ByteArray::internal_AllowFrom_T_622_ee023::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_edc39<U: Copy, T: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::internal_AllowFrom_T_622_24c8b::<U>(
        value,
    )
}

#[inline]
pub unsafe fn internal_Is_Tagged_ClearedWeakValue_202_3df65<T: Copy, U: Copy>(value: Tagged_ClearedWeakValue) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<T, Weak<U>>>::internal_AllowFrom_Tagged_ClearedWeakValue_622_86945(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn Is_Tagged_HeapObject<T: Copy>(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::AllowFrom_Tagged_HeapObject(value)
}

#[inline]
pub unsafe fn Is_Tagged_Object<T: Copy>(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::AllowFrom_Tagged_Object(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_bf497<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<U>>>::internal_AllowFrom_T_622_bc953::<T>(
        value,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn Is_Tagged_ReadOnly_HeapObject<T: Copy>(value: Tagged_ReadOnly_HeapObject) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::AllowFrom_Tagged_ReadOnly_HeapObject(
        value,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn Is_Tagged_Smi<T: Copy>(value: Tagged_Smi) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::AllowFrom_Tagged_Smi(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_09237<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<U>>>::internal_AllowFrom_T_622_7a8f9::<T>(
        value,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_27b27<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_e82cb::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn Is_Tagged_Union_Smi_FixedArray<T: Copy>(value: Tagged_Union_Smi_FixedArray) -> bool {
    internal_CastTraitsImpl_6e083::<internal_Union_e13b5<FixedArray, Weak<T>>>::AllowFrom_Tagged_Union_Smi_FixedArray(
        value,
    )
}

#[inline]
pub unsafe fn internal_Is_T_202_b779b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_f3d29::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_4f7e1<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_T_622_fef19::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ba4bf<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_FixedArray_Weak_FixedArray>::internal_AllowFrom_T_622_5e617::<T>(value)
}

#[inline]
pub unsafe fn Is_JSPrototype_Object(value: Tagged_Object) -> bool {
    CastTraitsImpl_JSPrototype::internal_AllowFrom_Object_Tagged_Object_622_d9bf4(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_f73d3<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_T_622_54b93::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_5250b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_T_622_01c99::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_981c1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_T_622_c4c9b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_94661<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_T_622_5ea99::<T, U, V>(
        value,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_af31d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_ReadOnly_FixedArray_ByteArray>::internal_AllowFrom_T_622_343f9::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_f5fe9<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_T_622_9db53::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_40691<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_T_622_6407f::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_be1c7<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_T_622_e80f9::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_5ffcb<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_T_622_5e5a9::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_cd751<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_2cbb>::internal_AllowFrom_T_622_b06cb::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ff9d5<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_T_622_849a9::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e7c25<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_T_622_99a41::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_a82c1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_T_622_ef905::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_5036b<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_T_622_a5195::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_c9591<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    CastTraitsImpl_Union_Smi_FixedArray::internal_AllowFrom_T_622_18921::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ce327<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_T_622_59ecb::<U>(value)
}

#[inline]
pub unsafe fn Is_JSAny_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_Object_Tagged_Object_622_2f096(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_3356d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_T_622_02c79::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_099cf<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_T_622_e607b::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_c0f2f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_T_622_840c1::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_f7e39<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<JSAny>::internal_AllowFrom_T_622_e4b5f::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_9e4b7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_T_622_6bd33::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_f7273<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_T_622_382e7::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_f653b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_T_622_9e6b3::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_898cd<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_T_622_f1c5d::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_18647<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<JSPrimitive>::internal_AllowFrom_T_622_008f5::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_f307b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_T_622_e5907::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_6129d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_T_622_eba33::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d7541<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_T_622_2df1b::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_5ddd5<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_T_622_b8a7f::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_09a67<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    CastTraitsImpl_Number::internal_AllowFrom_T_622_11c03::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_6a33f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_T_622_a3685::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ba583<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_T_622_21c2d::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_ba14b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_T_622_66281::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_3ea2b<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_T_622_343e7::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_d59fd<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<MaybeObject>::internal_AllowFrom_T_622_18f75::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_2944b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_T_622_0aacf::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_679fd<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_T_622_6ce55::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_c5e7f<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_T_622_df7e9::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_09957<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_T_622_068d3::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_e11f3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_ReadOnly_FixedArray>::internal_AllowFrom_T_622_61bc3::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_e3247<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_59cb3::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_28ccb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_5ddfd::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_7a97d<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_ac151::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_d34b3<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_f3e4b::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_d7801<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_a1263::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_64b47<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Smi_Weak_FixedArray>::internal_AllowFrom_T_622_17495::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_04a69<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_T_622_1b4b7::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_6bbf9<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_T_622_e9683::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_0d6f7<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_T_622_c0fdf::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_596bd<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_T_622_80b67::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_04169<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_ByteArray>::internal_AllowFrom_T_622_6a18f::<T>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4e93d<T: Copy, const N: bool>(value: T) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_3cd15::<T, N>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_80d61<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_297a1::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_47317<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_8d239::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4ef67<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_6e083::<Union_Weak_FixedArray_Weak_ByteArray>::internal_AllowFrom_T_622_c70ed::<T>(value)
}

#[inline]
pub unsafe fn Is_cb19(value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmDispatchTable>::AllowFrom_WasmDispatchTable(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_7c2af<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmExportedFunctionData>::internal_AllowFrom_T_166_2ffd1::<U>(value)
}

#[inline]
pub unsafe fn Is_d866(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmExportedFunctionData>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_0982a(value)
}

#[inline]
pub unsafe fn Is_WasmFuncRef_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmFuncRef>::internal_AllowFrom_Object_Tagged_Object_166_4123d(value)
}

#[inline]
pub unsafe fn Is_WasmFunctionData_5f48(value: Tagged_Union_Smi_TrustedObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmFunctionData>::internal_AllowFrom_Union_Smi_TrustedObject_Tagged_Union_Smi_TrustedObject_166_023c9(value)
}

#[inline]
pub unsafe fn Is_WasmImportData_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmImportData>::internal_AllowFrom_Object_Tagged_Object_166_dd81f(value)
}

#[inline]
pub unsafe fn Is_WasmImportData_TrustedObject(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmImportData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_c52d2(
        value,
    )
}

#[inline]
pub unsafe fn Is_WasmInstanceObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmInstanceObject>::internal_AllowFrom_Object_Tagged_Object_166_6a5ec(value)
}

#[inline]
pub unsafe fn Is_WasmModuleObject_Object(value: Tagged_Object) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmModuleObject>::internal_AllowFrom_Object_Tagged_Object_166_6f085(value)
}

#[inline]
pub unsafe fn Is_WasmNull_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmNull>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_34530(value)
}

#[inline]
pub unsafe fn Is_WasmObject_HeapObject(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmObject>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_745b0(value)
}

#[inline]
pub unsafe fn Is_2fe1(value: Tagged_HeapObject) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmTrustedInstanceData>::internal_AllowFrom_HeapObject_Tagged_HeapObject_166_cead0(
        value,
    )
}

#[inline]
pub unsafe fn Is_8e48(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    internal_CastTraitsImpl_c3f95::<WasmTrustedInstanceData>::internal_AllowFrom_TrustedObject_Tagged_TrustedObject_166_6d11e(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_67b8d<T: Copy, U: Copy, const N: bool>(value: T) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<U>>::internal_AllowFrom_T_596_618a5::<T, N>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_e1305<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::internal_AllowFrom_T_596_cc857::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_3d653<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::internal_AllowFrom_T_596_92739::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_640dd<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<ByteArray>>::internal_AllowFrom_T_596_71587::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_a5e4d<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::internal_AllowFrom_T_596_4a431::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_5c1a5<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::internal_AllowFrom_T_596_f5151::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_dace3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<FixedArray>>::internal_AllowFrom_T_596_4d22b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_30bb3<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::internal_AllowFrom_T_596_2ac07::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Is_T_202_d31bb<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::internal_AllowFrom_T_596_a62a5::<U>(value)
}

#[inline]
pub unsafe fn internal_Is_T_202_4797d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    internal_CastTraitsImpl_c5fcf::<Weak<HeapObject>>::internal_AllowFrom_T_596_35ac3::<T>(value)
}

#[inline]
pub unsafe fn Is_ExtendedMap(obj: *const HeapObject) -> bool {
    Is_ExtendedMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_ExternalOneByteString(obj: *const HeapObject) -> bool {
    Is_ExternalOneByteString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_False(obj: *const HeapObject) -> bool {
    Is_False_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_InternalizedString(obj: *const HeapObject) -> bool {
    Is_InternalizedString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArgumentsObject(obj: *const HeapObject) -> bool {
    Is_JSArgumentsObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArray(obj: *const HeapObject) -> bool {
    Is_JSArray_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArrayBuffer(obj: *const HeapObject) -> bool {
    Is_JSArrayBuffer_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSArrayIterator(obj: *const HeapObject) -> bool {
    Is_JSArrayIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSDate(obj: *const HeapObject) -> bool {
    Is_JSDate_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_d493(obj: *const HeapObject) -> bool { Is_9aa9(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_JSGeneratorObject(obj: *const HeapObject) -> bool {
    Is_JSGeneratorObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSGlobalObject(obj: *const HeapObject) -> bool {
    Is_JSGlobalObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSGlobalProxy(obj: *const HeapObject) -> bool {
    Is_JSGlobalProxy_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSMap(obj: *const HeapObject) -> bool {
    Is_JSMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSMapIterator(obj: *const HeapObject) -> bool {
    Is_JSMapIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSObject(obj: *const HeapObject) -> bool {
    Is_JSObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSPrimitiveWrapper(obj: *const HeapObject) -> bool {
    Is_JSPrimitiveWrapper_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSProxy(obj: *const HeapObject) -> bool {
    Is_JSProxy_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSRegExp(obj: *const HeapObject) -> bool {
    Is_JSRegExp_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSSet(obj: *const HeapObject) -> bool {
    Is_JSSet_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSSetIterator(obj: *const HeapObject) -> bool {
    Is_JSSetIterator_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSTypedArray(obj: *const HeapObject) -> bool {
    Is_JSTypedArray_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSWeakMap(obj: *const HeapObject) -> bool {
    Is_JSWeakMap_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_JSWeakSet(obj: *const HeapObject) -> bool {
    Is_JSWeakSet_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_NativeContext(obj: *const HeapObject) -> bool {
    Is_NativeContext_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_Null(obj: *const HeapObject) -> bool { Is_Null_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_SeqOneByteString(obj: *const HeapObject) -> bool {
    Is_SeqOneByteString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_SourceTextModule(obj: *const HeapObject) -> bool {
    Is_SourceTextModule_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_String_(obj: *const HeapObject) -> bool {
    Is_String__HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_Symbol(obj: *const HeapObject) -> bool {
    Is_Symbol_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_ThinString(obj: *const HeapObject) -> bool {
    Is_ThinString_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_True(obj: *const HeapObject) -> bool { Is_True_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj)) }

#[inline]
pub unsafe fn Is_Undefined(obj: *const HeapObject) -> bool {
    Is_Undefined_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn Is_WasmObject(obj: *const HeapObject) -> bool {
    Is_WasmObject_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

/// C++ versions for `Is<T>` that accept pointers and references.
pub unsafe fn internal_Is_BasePage_ref_222_8c2e7(value: *const BasePage) -> bool {
    CastTraits_LargePage::AllowFrom(value)
}

pub unsafe fn internal_Is_BasePage_ref_222_2ddc9(value: *const BasePage) -> bool {
    CastTraits_MutablePage::AllowFrom(value)
}

pub unsafe fn internal_Is_BasePage_ref_222_83bb5(value: *const BasePage) -> bool {
    CastTraits_NormalPage::AllowFrom(value)
}

pub unsafe fn internal_Is_BasePage_ref_222_0b559(value: *const BasePage) -> bool {
    CastTraits_ReadOnlyPage::AllowFrom(value)
}

pub unsafe fn Is_LargePage_MutablePage(value: *const MutablePage) -> bool {
    CastTraits_LargePage::AllowFrom(value as *const BasePage)
}

pub unsafe fn Is_NormalPage_MutablePage(value: *const MutablePage) -> bool {
    CastTraits_NormalPage::AllowFrom(value as *const BasePage)
}

pub unsafe fn internal_Is_BasePage_ref_227_6d2e5(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_222_8c2e7(value)
}

pub unsafe fn internal_Is_BasePage_ref_227_64c2d(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_222_2ddc9(value)
}

pub unsafe fn internal_Is_BasePage_ref_227_3a6e3(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_222_83bb5(value)
}

pub unsafe fn internal_Is_BasePage_ref_227_b7f29(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_222_0b559(value)
}

pub unsafe fn Is_LargePage_MutablePage_227(value: *mut MutablePage) -> bool { Is_LargePage_MutablePage(value) }

pub unsafe fn Is_NormalPage_MutablePage_227(value: *mut MutablePage) -> bool { Is_NormalPage_MutablePage(value) }

pub unsafe fn internal_Is_BasePage_ptr_237_4530b(value: *mut BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_8c2e7(value)
}

pub unsafe fn internal_Is_BasePage_ptr_237_04d71(value: *mut BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_2ddc9(value)
}

pub unsafe fn internal_Is_BasePage_ptr_237_4429b(value: *mut BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_83bb5(value)
}

pub unsafe fn internal_Is_BasePage_ptr_237_089b7(value: *mut BasePage) -> bool {
    !value.is_null() && internal_Is_BasePage_ref_222_0b559(value)
}

/// `UncheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// without checking the type of value.
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_a746d<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_eea31<To: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_56155<To: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_1b01b<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_43efd<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_f030b<To: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_a5e81<T: Copy, To: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99<To: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_fd9d3<To: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_bf3e3<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_ace17<T: Copy, To: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef<To: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Tagged_c3d49::<To, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_564bb<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_cc6bf<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_f05bb<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_5d3b5<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_4d053<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> Tagged_ClearedWeakValue {
    Tagged_ClearedWeakValue::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_HeapObject(
    value: Tagged_HeapObject,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    internal_Tagged_c3d49::<FieldType, Tagged_Object>::internal_new_usize_4fbfc(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_FieldType_Object(value: Tagged_Object) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    internal_Tagged_c3d49::<FieldType, Tagged_Object>::internal_new_usize_4fbfc(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_2e9d3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_3faed<Smi, T, Weak<T>>, TaggedImpl<0, usize>>,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    internal_Tagged_c3d49::<FieldType, Tagged_Object>::internal_new_usize_4fbfc(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_453ed<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_FieldType(
    value: internal_Tagged_c3d49<FieldType, Tagged_Object>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_HeapObject(value: Tagged_HeapObject) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Object(value: Tagged_Object) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_2a845<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Smi(value: Tagged_Smi) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_0fee9<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_e8fe1<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_f51f7<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_f3179<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> Tagged_HeapObject {
    Tagged_HeapObject::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Map_FieldType(
    value: internal_Tagged_c3d49<FieldType, Tagged_Object>,
) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_usize_70aa1(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_fc677<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Object(value: Tagged_Object) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_e8a1b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_96e79<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_93bb3<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_64927<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_cf307<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> Tagged_Object {
    Tagged_Object::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_d91a7<T: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b76f9<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_9a42b<T: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_f03b9<T: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_d36a7<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_3e463<T: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_1aa9d<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_45601<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_5e5e3<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7<T: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_Tagged_c7fbf::<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>::internal_new_usize_44dd9(
        value.base.ptr(),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b5e3d<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.ptr())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_f3753<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.base.ptr())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_fc851<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.ptr())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_5d641<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.ptr())
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_UncheckedCast_T_244_10037<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> Tagged_ReadOnly_HeapObject {
    Tagged_ReadOnly_HeapObject::internal_new_usize_555a8(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_d8e2d<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Object(value: Tagged_Object) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_58f65<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_Smi_Smi(value: Tagged_Smi) -> Tagged_Smi { Tagged_Smi::new_usize(value.base.ptr()) }

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_cd381<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_ed9ff<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_581f7<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_6f85d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> Tagged_Smi {
    Tagged_Smi::new_usize(value.base.base.ptr())
}

#[inline]
pub unsafe fn UncheckedCast_TaggedIndex_Object(value: Tagged_Object) -> Tagged_TaggedIndex {
    Tagged_TaggedIndex::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_8da91<To: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_Tagged_351e1::<To, Tagged_HeapObject>::internal_new_usize_eb8cf(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_3f9b3<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_Tagged_351e1::<To, Tagged_HeapObject>::internal_new_usize_eb8cf(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_756ed<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_Tagged_351e1::<To, Tagged_HeapObject>::internal_new_usize_eb8cf(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_4fddf<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_Tagged_351e1::<To, Tagged_HeapObject>::internal_new_usize_eb8cf(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_de689<T: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_c5a15<To: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_Tagged_351e1::<To, Tagged_HeapObject>::internal_new_usize_eb8cf(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_7b4e1<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_56211<T: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_9502f<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_ebfed<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1<T: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>::internal_new_usize_eb8cf(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_81535<From: Copy, T: Copy, U: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_7da1b<T: Copy, U: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_cfdf5<T: Copy, U: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b2761<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1<T: Copy, U: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_3bf1d<T: Copy, U: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_4b551<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_7bf55<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_351e1<To, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<To, TaggedImpl<0, usize>>::internal_new_usize_dcead(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f<T: Copy, U: Copy>(
    value: Tagged_Union_Smi_FixedArray,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_0eeb9<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159<T: Copy, U: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_Tagged_351e1::<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>::internal_new_usize_dcead(
        value.base.ptr(),
    )
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_822fb<To: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_e8afd<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9<To: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_f6b67<To: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_e667d<T: Copy, To: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b<To: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_27123<To: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_5326f<T: Copy, To: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_36835<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_4cac1<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_1197f<T: Copy, To: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd<To: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_Tagged_351e1::<To, Tagged_Object>::internal_new_usize_380c7(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_c0239<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_e3259<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_20de9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_2c27b<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_74a8f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> Tagged_MaybeObject {
    Tagged_MaybeObject::internal_new_usize_ac83d(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_26c35<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ClearedWeakValue_244_80a87<T: Copy>(
    value: Tagged_ClearedWeakValue,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_HeapObject_244_115ff<T: Copy>(
    value: Tagged_HeapObject,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Object_244_e7f6d<T: Copy>(
    value: Tagged_Object,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_d2c37<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> internal_Tagged_91371<Weak<U>> {
    internal_Tagged_91371::<Weak<U>>::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_7144f<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Smi_244_acc37<T: Copy>(
    value: Tagged_Smi,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_4c571<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> internal_Tagged_91371<Weak<U>> {
    internal_Tagged_91371::<Weak<U>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b508f<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_84be1<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b4a15<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> internal_Tagged_91371<Weak<U>> {
    internal_Tagged_91371::<Weak<U>>::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f<T: Copy>(
    value: Tagged_Weak_HeapObject,
) -> internal_Tagged_91371<Weak<T>> {
    internal_Tagged_91371::<Weak<T>>::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_51df7<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b6d1b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_b3b03<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_53fdb<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.ptr())
}

#[inline]
pub unsafe fn internal_UncheckedCast_T_244_ca90b<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
) -> Tagged_Weak_HeapObject {
    Tagged_Weak_HeapObject::new(value.base.base.ptr())
}

/// `TryCast<T>(value, &out)` casts `value` to a tagged object of type `T` and
/// writes the value to `out`, returning true if the cast succeeded and false if
/// it failed.
#[inline]
pub unsafe fn TryCast_AccessorPair_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<AccessorPair>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_AccessorPair_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, AccessorPair>(value);
    true
}

#[inline]
pub unsafe fn TryCast_AccessorPair_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<AccessorPair, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_AccessorPair_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<AccessorPair>(value);
    true
}

#[inline]
pub unsafe fn TryCast_55aa(
    value: DirectHandle<HeapObject>,
    out: *mut DirectHandle<ArrayBoilerplateDescription>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_41c8(value) {
        return false;
    }
    *out = UncheckedCast_128::<HeapObject, ArrayBoilerplateDescription>(value);
    true
}

#[inline]
pub unsafe fn TryCast_0db3(value: Handle<HeapObject>, out: *mut Handle<ArrayBoilerplateDescription>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c587(value) {
        return false;
    }
    *out = UncheckedCast::<HeapObject, ArrayBoilerplateDescription>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ByteArray_ptr_281_7a675<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f305f::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<From, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_94cdd<To: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_c3d49<To, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<To>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_f030b::<To>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ByteArray_ptr_281_88a39<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_14885::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a5e81::<T, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ByteArray_ptr_281_b0b23<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e23b9::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<T, ByteArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ByteArray_ptr_281_19b89<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_98d49::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<internal_Union_e13b5<T, U>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ByteArray_ptr_281_d637d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_166af::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ace17::<T, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_b73f(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_26b05::<TrustedObject>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<TrustedObject, BytecodeArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tagged_BytecodeArray_ptr<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_da579::<internal_Union_e13b5<T, U>>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<T, U>, BytecodeArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_6141(
    value: DirectHandle<Union_Code_BytecodeArray_Undefined>,
    out: *mut DirectHandle<BytecodeArray>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_e801(value) {
        return false;
    }
    *out = UncheckedCast_128::<Union_Code_BytecodeArray_Undefined, BytecodeArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_BytecodeArray_732f(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_BytecodeArray_5092(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, BytecodeArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ClearedWeakValue_ptr_281_37973<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_3c9e7::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_564bb::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ClearedWeakValue_ptr_281_b926f<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_493b1::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_cc6bf::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ClearedWeakValue_ptr_281_9f9bf<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4496b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_f05bb::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ClearedWeakValue_ptr_281_0da87<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e4995::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d3b5::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ClearedWeakValue_ptr_281_c07a1<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_ClearedWeakValue,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_2c4bb::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4d053::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_TrustedObject_Tagged(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_6239f::<TrustedObject>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<TrustedObject, Code>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Code_30ca(
    value: DirectHandle<Union_Code_BytecodeArray_Undefined>,
    out: *mut DirectHandle<Code>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Code_fc7b(value) {
        return false;
    }
    *out = UncheckedCast_128::<Union_Code_BytecodeArray_Undefined, Code>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tagged_Code_ptr<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
    out: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_b07f3::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, T>, Code>(value);
    true
}

#[inline]
pub unsafe fn TryCast_DataHandler_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<DataHandler, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_DataHandler_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DataHandler>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ExternalString_String__Tagged(
    value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ExternalString_String_(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<String_, ExternalString>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_FixedArray_ptr_281_6d17d<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_fc17d::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<From, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FixedArray_Object_Handle(value: Handle<Object>, out: *mut Handle<FixedArray>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_FixedArray_Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_FixedArray_ptr_281_faaab<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_04cbd::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a5e81::<T, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_FixedArray_ptr_281_d828b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7a517::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<T, ByteArray>, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_FixedArray_ptr_281_cc0a3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d0317::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_bf3e3::<internal_Union_e13b5<T, U>, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_FixedArray_ptr_281_c2775<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e903::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ace17::<T, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_FreeSpace_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_FreeSpace_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FreeSpace>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapNumber_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapNumber_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<HeapNumber>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_30717<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_905e7::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_453ed::<From>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_FieldType_Tagged(
    value: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_FieldType(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_FieldType(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_HeapObject_Tagged(value: Tagged_HeapObject, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_HeapObject(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, HeapObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_Handle(value: Handle<Object>, out: *mut Handle<HeapObject>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_HeapObject_Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, HeapObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Object_Tagged(value: Tagged_Object, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Object(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_14487<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_54201::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2a845::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_HeapObject_Smi_Tagged(value: Tagged_Smi, out: *mut Tagged_HeapObject) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_HeapObject_Smi(value) {
        return false;
    }
    *out = UncheckedCast_HeapObject_Smi(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_6120f<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_8f3e1::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0fee9::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_53ba9<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_51d3d::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8fe1::<internal_Union_e13b5<T, U>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_58e51<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_aa0d9::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_f51f7::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_HeapObject_ptr_281_cfbe7<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e9cd9::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_f3179::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Hole_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Hole, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Hole_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Hole>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5b58(value: DirectHandle<String_>, out: *mut DirectHandle<InternalizedString>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_InternalizedString_String_(value) {
        return false;
    }
    *out = UncheckedCast_128::<String_, InternalizedString>(value);
    true
}

#[inline]
pub unsafe fn TryCast_InterpreterData_3adc(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_InterpreterData_TrustedObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<TrustedObject, InterpreterData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_InterpreterData_8c70(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_InterpreterData_ad4c(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, InterpreterData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArray_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSArray>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSArray_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<JSArrayBuffer>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_b885(
    value: DirectHandle_Union_JSArrayBuffer_Undefined,
    out: *mut DirectHandle<JSArrayBuffer>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_d726(value) {
        return false;
    }
    *out = UncheckedCast_128::<internal_Union_e13b5<JSArrayBuffer, Undefined>, JSArrayBuffer>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSArrayBuffer_dde0(
    value: Tagged_Union_JSArrayBuffer_Undefined,
    out: *mut internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSArrayBuffer_064c(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<JSArrayBuffer, Undefined>, JSArrayBuffer>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSBoundFunction_ae4a(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSBoundFunction>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSBoundFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSBoundFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_HeapObject_Handle(value: Handle<HeapObject>, out: *mut Handle<JSFunction>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_HeapObject(value) {
        return false;
    }
    *out = UncheckedCast::<HeapObject, JSFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSFunction>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSFunction_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<JSFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSFunction_JSAny_Handle(value: Handle<JSAny>, out: *mut Handle<JSFunction>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSFunction_JSAny(value) {
        return false;
    }
    *out = UncheckedCast::<JSAny, JSFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSGlobalObject_JSObject_Tagged(
    value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<JSGlobalObject, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSGlobalObject_JSObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<JSObject, JSGlobalObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSObject_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPromise_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSPromise>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSPromise_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSPromise>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<JSReceiver>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSReceiver_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSReceiver>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_Object_Handle(value: Handle<Object>, out: *mut Handle<JSReceiver>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSReceiver_Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, JSReceiver>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_JSPrototype_Tagged(
    value: Tagged_JSPrototype,
    out: *mut internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_c682b::<JSReceiver, Null>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSReceiver_JSAny_DirectHandle(
    value: DirectHandle<JSAny>,
    out: *mut DirectHandle<JSReceiver>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSReceiver_JSAny_DirectHandle_JSAny(value) {
        return false;
    }
    *out = UncheckedCast_128::<JSAny, JSReceiver>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSTypedArray_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<JSTypedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSTypedArray_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<JSTypedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_c6af(value: DirectHandle<Object>, out: *mut DirectHandle<JSWrappedFunction>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSWrappedFunction_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSWrappedFunction>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Map_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Map_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Map_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Map_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<Map>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Module_Object_Handle(value: Handle<Object>, out: *mut Handle<Module>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_Module_Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, Module>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_93b7f<const N: i32>(
    value: Handle<internal_Module_InState_25c13<Module, N>>,
    out: *mut Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is::<N>(value) {
        return false;
    }
    *out = UncheckedCast::<internal_Module_InState_25c13<Module, N>, internal_Module_InState_25c13<SourceTextModule, N>>(
        value,
    );
    true
}

#[inline]
pub unsafe fn TryCast_cbd9(
    value: DirectHandle<Module_InState_Module_1_2>,
    out: *mut DirectHandle<Module_InState_SourceTextModule_1_2>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_92fa(value) {
        return false;
    }
    *out = UncheckedCast_128::<Module_InState_Module_1_2, Module_InState_SourceTextModule_1_2>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ae07(
    value: DirectHandle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
    out: *mut DirectHandle<Module_InState_SourceTextModule_1_2>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3cd0(value) {
        return false;
    }
    *out = UncheckedCast_128::<Module_InState_SourceTextModule_1_2_3_5_6_7, Module_InState_SourceTextModule_1_2>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Name_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Name, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Name_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Name>(value);
    true
}

#[inline]
pub unsafe fn TryCast_NativeContext_b6a4(value: DirectHandle<Context>, out: *mut DirectHandle<NativeContext>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_NativeContext_Context(value) {
        return false;
    }
    *out = UncheckedCast_128::<Context, NativeContext>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Object_ptr_281_058cf<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Object,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_8198b::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_fc677::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Object_ptr_281_6b9eb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Object,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7043d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8a1b::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Object_ptr_281_7e5a9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Object,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_2a0eb::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_96e79::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Object_ptr_281_6b863<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Object,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_545f3::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_93bb3::<internal_Union_e13b5<T, U>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Object_ptr_281_f8c39<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Object,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ac43b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_cf307::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_148a(
    value: DirectHandle<HeapObject>,
    out: *mut DirectHandle<ObjectBoilerplateDescription>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_e3ce(value) {
        return false;
    }
    *out = UncheckedCast_128::<HeapObject, ObjectBoilerplateDescription>(value);
    true
}

#[inline]
pub unsafe fn TryCast_d742(value: Handle<HeapObject>, out: *mut Handle<ObjectBoilerplateDescription>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_9328(value) {
        return false;
    }
    *out = UncheckedCast::<HeapObject, ObjectBoilerplateDescription>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Oddball_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Oddball, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Oddball_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Oddball>(value);
    true
}

#[inline]
pub unsafe fn TryCast_OptimizedOut_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<OptimizedOut, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_OptimizedOut_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<OptimizedOut>(value);
    true
}

#[inline]
pub unsafe fn TryCast_PrototypeInfo_7a39(
    value: internal_Tagged_351e1<Union_Smi_4234, Tagged_Object>,
    out: *mut internal_Tagged_c3d49<PrototypeInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_PrototypeInfo_161b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<Union_Smi_4234, PrototypeInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2ccd(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<PrototypeSharedClosureInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1e39(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<PrototypeSharedClosureInfo>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_ByteArray_ptr_281_8d611<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7ff09::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b76f9::<From, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_f1751<T: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_846eb::<ReadOnly<T>>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_9a42b::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_ByteArray_ptr_281_4bdab<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4eb81::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_d36a7::<T, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_ByteArray_ptr_281_56609<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_b0bd7::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1aa9d::<T, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_ByteArray_ptr_281_17af3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_a18ad::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<internal_Union_e13b5<T, U>, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_ByteArray_ptr_281_9653d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_ReadOnly_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_b5125::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5e5e3::<T, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_FixedArray_ptr_281_44b8b<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ca9a5::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b76f9::<From, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_FixedArray_ptr_281_8afa9<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e948b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_d36a7::<T, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_FixedArray_ptr_281_e2c75<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_3d5b5::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1aa9d::<T, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_FixedArray_ptr_281_573db<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d4289::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_45601::<internal_Union_e13b5<T, U>, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_FixedArray_ptr_281_57865<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_ReadOnly_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_35a7b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5e5e3::<T, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_HeapObject_ptr_281_3bf5f<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5dad1::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b5e3d::<From>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_HeapObject_ptr_281_2ea89<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_8ce0b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_f3753::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_HeapObject_ptr_281_ef0ab<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_c2a47::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_fc851::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_HeapObject_ptr_281_7bb4f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_68213::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5d641::<internal_Union_e13b5<T, U>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_ReadOnly_HeapObject_ptr_281_e9959<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_ReadOnly_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7a1c3::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_10037::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ScopeInfo_1f02(
    value: internal_Tagged_351e1<Union_ScopeInfo_5fcd, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ScopeInfo_f053(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<Union_ScopeInfo_5fcd, ScopeInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_ScopeInfo_651f(
    value: internal_Tagged_351e1<Union_Smi_String__ScopeInfo, Tagged_Object>,
    out: *mut internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_ScopeInfo_2602(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<Union_Smi_String__ScopeInfo, ScopeInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Script_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Script, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Script_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Script>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Script_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<Script, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Script_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<Script>(value);
    true
}

#[inline]
pub unsafe fn TryCast_5d64(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SharedFunctionInfo_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SharedFunctionInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_4502(value: DirectHandle<Object>, out: *mut DirectHandle<SharedFunctionInfo>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SharedFunctionInfo_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, SharedFunctionInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SharedFunctionInfo_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SharedFunctionInfo_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<SharedFunctionInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SharedFunctionInfo_JSAny_Handle(
    value: Handle<JSAny>,
    out: *mut Handle<SharedFunctionInfo>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SharedFunctionInfo_JSAny(value) {
        return false;
    }
    *out = UncheckedCast::<JSAny, SharedFunctionInfo>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Smi_ptr_281_82313<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_955e1::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_d8e2d::<From>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Smi_Object_Tagged(value: Tagged_Object, out: *mut Tagged_Smi) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Smi_Object(value) {
        return false;
    }
    *out = UncheckedCast_Smi_Object(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Smi_ptr_281_91043<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_b1bb1::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_58f65::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Smi_ptr_281_ce119<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_055fd::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_cd381::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Smi_ptr_281_1e5a9<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_22d3d::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ed9ff::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Smi_ptr_281_9a48d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Smi,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_de557::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_6f85d::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_Module_Handle(
    value: Handle<Module>,
    out: *mut Handle<SourceTextModule>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SourceTextModule_Module(value) {
        return false;
    }
    *out = UncheckedCast::<Module, SourceTextModule>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_Module_Tagged(
    value: internal_Tagged_c3d49<Module, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4531b::<Module>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<Module, SourceTextModule>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SourceTextModule_61f1(
    value: DirectHandle<Module_InState_Module_1_2>,
    out: *mut DirectHandle<SourceTextModule>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_SourceTextModule_98ce(value) {
        return false;
    }
    *out = UncheckedCast_128::<Module_InState_Module_1_2, SourceTextModule>(value);
    true
}

#[inline]
pub unsafe fn TryCast_String__Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_String__Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<String_>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Symbol_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Symbol_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<Symbol>(value);
    true
}

#[inline]
pub unsafe fn TryCast_SyntheticModule_9c16(
    value: DirectHandle<Module>,
    out: *mut DirectHandle<SyntheticModule>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_SyntheticModule_Module(value) {
        return false;
    }
    *out = UncheckedCast_128::<Module, SyntheticModule>(value);
    true
}

#[inline]
pub unsafe fn TryCast_TemplateInfo_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<TemplateInfo, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TemplateInfo_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TemplateInfo>(value);
    true
}

#[inline]
pub unsafe fn TryCast_TheHole_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<TheHole, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TheHole_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TheHole>(value);
    true
}

#[inline]
pub unsafe fn TryCast_TrustedByteArray_721d(
    value: Tagged_Union_Smi_TrustedByteArray,
    out: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TrustedByteArray_5150(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedByteArray>, TrustedByteArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3535(
    value: Tagged_Union_Smi_TrustedFixedArray,
    out: *mut internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_5d1e(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedFixedArray>, TrustedFixedArray>(value);
    true
}

#[inline]
pub unsafe fn TryCast_TrustedObject_f079(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_TrustedObject_8526(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, TrustedObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tuple2_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<Tuple2, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tuple2_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Tuple2>(value);
    true
}

#[inline]
pub unsafe fn TryCast_Tuple2_Object_Tagged(
    value: Tagged_Object,
    out: *mut internal_Tagged_c3d49<Tuple2, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tuple2_Object(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_56155::<Tuple2>(value);
    true
}

#[inline]
pub unsafe fn TryCast_1ceb(
    value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithPreparseData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_68da(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<UncompiledData, UncompiledDataWithPreparseData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_f8ee(
    value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c2a7(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<UncompiledData, UncompiledDataWithPreparseDataAndJob>(value);
    true
}

#[inline]
pub unsafe fn TryCast_e1de(
    value: Tagged_e5ba,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_c8c6(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<
        internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
        UncompiledDataWithPreparseDataAndJob,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_4a85(
    value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithoutPreparseData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_1487(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<UncompiledData, UncompiledDataWithoutPreparseData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_212a(
    value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_b67b(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<UncompiledData, UncompiledDataWithoutPreparseDataWithJob>(value);
    true
}

#[inline]
pub unsafe fn TryCast_2125(
    value: Tagged_e5ba,
    out: *mut internal_Tagged_c3d49<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_3051(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1b01b::<
        internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
        UncompiledDataWithoutPreparseDataWithJob,
    >(value);
    true
}

#[inline]
pub unsafe fn TryCast_f874(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_0503(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_3f9b3::<internal_Union_e13b5<Smi, TrustedObject>, Union_BytecodeArray_0e2d>(value);
    true
}

#[inline]
pub unsafe fn TryCast_c22b(
    value: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined, Tagged_HeapObject>,
    out: *mut Tagged_Union_Code_BytecodeArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_60ef(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4fddf::<
        Union_Code_BytecodeArray_Undefined,
        internal_Union_e13b5<Code, BytecodeArray>,
    >(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_ByteArray_ptr_281_80bdd<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_1f33f::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_756ed::<From, internal_Union_e13b5<FixedArray, ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_05965<T: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_58153::<T, ByteArray>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_de689::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_ByteArray_ptr_281_f23bb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f9b77::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7b4e1::<T, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_ByteArray_ptr_281_618a1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_6bc03::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4fddf::<
        internal_Union_e13b5<T, ByteArray>,
        internal_Union_e13b5<FixedArray, ByteArray>,
    >(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_ByteArray_ptr_281_7c55d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4c0e9::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_ByteArray_ptr_281_b7245<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_36061::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ebfed::<T, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_f03c5<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_edc39::<From, T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_81535::<From, FixedArray, Weak<T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_4fdf7<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<T, Weak<U>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_3df65::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<T, Weak<U>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_Tagged_HeapObject_T_281_fcb57<T: Copy>(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tagged_HeapObject::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<FixedArray, Weak<T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_Object_T_281_a9cb3<T: Copy>(
    value: Tagged_Object,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tagged_Object::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_cfdf5::<FixedArray, Weak<T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_6866d<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<U>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_bf497::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b2761::<T, FixedArray, Weak<U>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_Tagged_ReadOnly_HeapObject_T_281_f0da7<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tagged_ReadOnly_HeapObject::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<FixedArray, Weak<T>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_Tagged_Smi_T_281_80ff9<T: Copy>(
    value: Tagged_Smi,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tagged_Smi::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_3bf1d::<FixedArray, Weak<T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_679d9<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<U>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_09237::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4b551::<T, FixedArray, Weak<U>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_Weak_ByteArray_ptr_28_a2b43<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_FixedArray_Weak_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_27b27::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_FixedArray_Weak_ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_Tagged_Union_Smi_FixedArray_T_281_a162b<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_Tagged_Union_Smi_FixedArray::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<FixedArray, Weak<T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_Weak_ByteArray_ptr_28_43c57<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_FixedArray_Weak_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_b779b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, FixedArray, Weak<ByteArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_Weak_FixedArray_ptr_2_12e93<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_FixedArray_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4f7e1::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_FixedArray_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_FixedArray_Weak_FixedArray_ptr_2_d6869<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_FixedArray_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ba4bf::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, FixedArray, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSPrototype_Object_DirectHandle(
    value: DirectHandle<Object>,
    out: *mut DirectHandle_JSPrototype,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSPrototype_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, internal_Union_e13b5<JSReceiver, Null>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_60d8_ptr_281_217cd<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f73d3::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_756ed::<From, Union_ReadOnly_FixedArray_ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_60d8_ptr_281_37e5f<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5250b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7b4e1::<T, ReadOnly<FixedArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_60d8_ptr_281_75777<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_981c1::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4fddf::<internal_Union_e13b5<T, ByteArray>, Union_ReadOnly_FixedArray_ByteArray>(
        value,
    );
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_60d8_ptr_281_88d5d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_94661::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, ReadOnly<FixedArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_60d8_ptr_281_ea643<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_af31d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ebfed::<T, ReadOnly<FixedArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_5b2e_ptr_281_717df<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_5b2e,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f5fe9::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_81535::<From, ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_5b2e_ptr_281_9ae6d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_5b2e,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_40691::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b2761::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_5b2e_ptr_281_32fa3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_5b2e,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_be1c7::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4b551::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_5b2e_ptr_281_76aed<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_5b2e,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5ffcb::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_2cbb>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_5b2e_ptr_281_275e9<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_5b2e,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_cd751::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_FixedArray_ptr_281_f3399<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ff9d5::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8afd::<From, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_5f313<T: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_Tagged_ClearedWeakValue_202_58153::<Smi, T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<internal_Union_e13b5<Smi, T>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_FixedArray_ptr_281_d769f<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e7c25::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e667d::<T, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_FixedArray_ptr_281_b0aef<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_a82c1::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5326f::<T, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_FixedArray_ptr_281_078eb<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5036b::<T, U, V>(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_FixedArray_ptr_281_ae24d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_Smi_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_c9591::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1197f::<T, internal_Union_e13b5<Smi, FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSAny_ptr_281_15641<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ce327::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8afd::<From, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Object_DirectHandle(value: DirectHandle<Object>, out: *mut DirectHandle<JSAny>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_JSAny_Object_DirectHandle_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, JSAny>(value);
    true
}

#[inline]
pub unsafe fn TryCast_JSAny_Object_Handle(value: Handle<Object>, out: *mut Handle<JSAny>) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_JSAny_Object(value) {
        return false;
    }
    *out = UncheckedCast::<Object, JSAny>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSAny_ptr_281_93da3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_3356d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e667d::<T, JSAny>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSAny_ptr_281_4ae89<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_099cf::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5326f::<T, JSAny>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSAny_ptr_281_fc391<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_c0f2f::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, JSAny>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSAny_ptr_281_51ce5<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_351e1<JSAny, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f7e39::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1197f::<T, JSAny>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSPrimitive_ptr_281_39b6f<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_9e4b7::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8afd::<From, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSPrimitive_ptr_281_630e3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f7273::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e667d::<T, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSPrimitive_ptr_281_6fac9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f653b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5326f::<T, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSPrimitive_ptr_281_b2547<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_898cd::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_JSPrimitive_ptr_281_9859f<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_351e1<JSPrimitive, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_18647::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1197f::<T, JSPrimitive>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Number_ptr_281_7b2e3<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Number,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_f307b::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8afd::<From, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Number_ptr_281_5a4e5<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Number,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_6129d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e667d::<T, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Number_ptr_281_cbdad<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Number,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d7541::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5326f::<T, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Number_ptr_281_8b99f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Number,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5ddd5::<T, U, V>(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Number_ptr_281_9786f<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Number,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_09a67::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1197f::<T, internal_Union_e13b5<Smi, HeapNumber>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_MaybeObject_ptr_281_bcb01<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_6a33f::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_c0239::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_MaybeObject_ptr_281_5c189<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ba583::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e3259::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_MaybeObject_ptr_281_9d22b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_ba14b::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_20de9::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_MaybeObject_ptr_281_10b37<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_3ea2b::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_2c27b::<internal_Union_e13b5<T, U>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_MaybeObject_ptr_281_44e33<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_MaybeObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d59fd::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_74a8f::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_ReadOnly_FixedArray_ptr_281_05945<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_2944b::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e8afd::<From, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_ReadOnly_FixedArray_ptr_281_c8971<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_679fd::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_e667d::<T, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_ReadOnly_FixedArray_ptr_281_ceb07<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_c5e7f::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_5326f::<T, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_ReadOnly_FixedArray_ptr_281_0a28d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_09957::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_ReadOnly_FixedArray_ptr_281_a55e3<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e11f3::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_1197f::<T, Union_Smi_ReadOnly_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_e4a8f<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e3247::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_81535::<From, Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_f004d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_28ccb::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b2761::<T, Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_f34b3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7a97d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4b551::<T, Smi, Weak<FixedArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_9574d<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d34b3::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Smi_Weak_FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_b32c3<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d7801::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<From, Union_Smi_Weak_FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Smi_Weak_FixedArray_ptr_281_28a39<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_Smi_Weak_FixedArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_64b47::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, Smi, Weak<FixedArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Weak_FixedArray_ByteArray_ptr_28_d4f8b<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_04a69::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_81535::<From, Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Weak_FixedArray_ByteArray_ptr_28_09357<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_6bbf9::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b2761::<T, Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Weak_FixedArray_ByteArray_ptr_28_26c09<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_0d6f7::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4b551::<T, Weak<FixedArray>, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Weak_FixedArray_ByteArray_ptr_28_2fa45<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_596bd::<T, U, V>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Weak_FixedArray_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Union_Weak_FixedArray_ByteArray_ptr_28_0c5b7<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Union_Weak_FixedArray_ByteArray,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_04169::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, Weak<FixedArray>, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_7b2b3<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<internal_Tagged_c3d49<From, Tagged_HeapObject>, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_81535::<From, Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_7c283<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>, false>(
        value,
    ) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b2761::<T, Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_44e29<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4e93d::<internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>, false>(
        value,
    ) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4b551::<T, Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_dea85<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_80d61::<T, U>(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Weak_FixedArray_Weak_ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_85631<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_47317::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_7bf55::<From, Union_Weak_FixedArray_Weak_ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_6c12_ptr_281_c566d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_6c12,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4ef67::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_0eeb9::<T, Weak<FixedArray>, Weak<ByteArray>>(value);
    true
}

#[inline]
pub unsafe fn TryCast_affb(
    value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_cb19(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<WasmDispatchTable, WasmDispatchTable>(value);
    true
}

#[inline]
pub unsafe fn TryCast_d8c6(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<WasmExportedFunctionData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_d866(value) {
        return false;
    }
    *out =
        internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, WasmExportedFunctionData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_3311(
    value: internal_Tagged_c3d49<WasmFunctionData, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<WasmExportedFunctionData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_7c2af::<WasmFunctionData>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<WasmFunctionData, WasmExportedFunctionData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmFunctionData_8de0(
    value: Tagged_Union_Smi_TrustedObject,
    out: *mut internal_Tagged_c3d49<WasmFunctionData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmFunctionData_5f48(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, WasmFunctionData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmImportData_f5a7(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    out: *mut internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmImportData_TrustedObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_a746d::<TrustedObject, WasmImportData>(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmModuleObject_a2bf(
    value: DirectHandle<Object>,
    out: *mut DirectHandle<WasmModuleObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !crate::src::handles::handles::Is_WasmModuleObject_Object(value) {
        return false;
    }
    *out = UncheckedCast_128::<Object, WasmModuleObject>(value);
    true
}

#[inline]
pub unsafe fn TryCast_WasmNull_HeapObject_Tagged(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_c3d49<WasmNull, Tagged_HeapObject>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !Is_WasmNull_HeapObject(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmNull>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_3b3df<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<internal_Tagged_c3d49<From, Tagged_HeapObject>, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_26c35::<From, T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ClearedWeakValue_T_281_0db29<T: Copy>(
    value: Tagged_ClearedWeakValue,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_ClearedWeakValue, T, true>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ClearedWeakValue_244_80a87::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_HeapObject_T_281_22c7d<T: Copy>(
    value: Tagged_HeapObject,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_HeapObject, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_HeapObject_244_115ff::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_Object_T_281_f0b7b<T: Copy>(
    value: Tagged_Object,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Object, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Object_244_e7f6d::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_c8333<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut internal_Tagged_91371<Weak<U>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<
        internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
        U,
        false,
    >(value)
    {
        return false;
    }
    *out = internal_UncheckedCast_T_244_d2c37::<T, U>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_ReadOnly_HeapObject_T_281_d2409<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_7144f::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_Smi_T_281_d62b1<T: Copy>(
    value: Tagged_Smi,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Smi, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Smi_244_acc37::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_T_281_01429<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut internal_Tagged_91371<Weak<U>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>, U, false>(
        value,
    ) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_4c571::<T, U>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_ByteArray_ptr_281_62a81<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_e1305::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<internal_Union_e13b5<T, U>, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_ByteArray_ptr_281_cea8d<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_3d653::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<From, ByteArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_Tagged_Union_Smi_FixedArray_T_281_70609<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    out: *mut internal_Tagged_91371<Weak<T>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, T, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_84be1::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_ByteArray_ptr_281_131ad<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_91371<Weak<ByteArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_640dd::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b4a15::<T, ByteArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_FixedArray_ptr_281_87f2f<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_a5e4d::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<internal_Union_e13b5<T, U>, FixedArray>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_FixedArray_ptr_281_97441<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_5c1a5::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b508f::<From, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_FixedArray_ptr_281_624bd<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut internal_Tagged_91371<Weak<FixedArray>>,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_dace3::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b4a15::<T, FixedArray>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_bceeb<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<internal_Tagged_c3d49<From, Tagged_HeapObject>, HeapObject, false>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_51df7::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_00659<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<
        internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
        HeapObject,
        false,
    >(value)
    {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b6d1b::<T>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_1626b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_67b8d::<
        internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
        HeapObject,
        false,
    >(value)
    {
        return false;
    }
    *out = internal_UncheckedCast_T_244_b3b03::<T>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_44869<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_30bb3::<T, U>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_53fdb::<internal_Union_e13b5<T, U>>(value);
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_216d1<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_d31bb::<From>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_53fdb::<From>(value);
    true
}

#[inline]
pub unsafe fn internal_TryCast_T_Tagged_Weak_HeapObject_ptr_281_3023f<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    out: *mut Tagged_Weak_HeapObject,
) -> bool {
    // See SbxCast for why only TrustedObject, Smi, and Oddball are allowed.
    if !internal_Is_T_202_4797d::<T>(value) {
        return false;
    }
    *out = internal_UncheckedCast_T_244_ca90b::<T>(value);
    true
}

#[inline]
pub unsafe fn TryCast_LargePage_BasePage(value: *mut BasePage, out: *mut *mut LargePage) -> bool {
    if !internal_Is_BasePage_ptr_237_4530b(value) {
        return false;
    }
    *out = value as *mut LargePage;
    true
}

#[inline]
pub unsafe fn TryCast_MutablePage_BasePage(value: *mut BasePage, out: *mut *mut MutablePage) -> bool {
    if !internal_Is_BasePage_ptr_237_04d71(value) {
        return false;
    }
    *out = value as *mut MutablePage;
    true
}

/// `GCSafeCast<T>(value)` casts `object` to a tagged object of type `T` and
/// should be used when the cast can be called from within a GC. The case all
/// includes a debug check that `object` is either a tagged object of type `T`,
/// or one of few special cases possible during GC (see GCAwareObjectTypeCheck):
/// 1) `object` was already evacuated and the forwarding address refers to a
///     tagged object of type `T`.
/// 2) During Scavenger, `object` is a large object.
/// 3) During a conservative Scavenger, `object` is a pinned object.
pub unsafe fn GCSafeCast<T: Copy>(
    object: Tagged_Object,
    heap: *const Heap,
) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Object_244_56155::<T>(object)
}

/// Check if a value holder is null -- used for Cast DCHECKs, so that null
/// handles pass the check.
#[inline]
pub unsafe fn NullOrIs_AtomRegExpData_TrustedObject_Tagged_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_fab0d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f305f::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb<T: Copy>(value: Tagged_ClearedWeakValue) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_Tagged_ClearedWeakValue_202_846eb::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_85535<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_14885::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_2fa59<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e23b9::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_1facf<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_98d49::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_83f23<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_166af::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_BytecodeArray_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_26b05::<TrustedObject>(value)
}

#[inline]
pub unsafe fn NullOrIs_BytecodeArray_f935(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_BytecodeArray_5092(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_d3dff<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_3c9e7::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_218f3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_493b1::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_f68d9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4496b::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_d091d<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e4995::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_467c3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_2c4bb::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_e1339<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_6239f::<U>(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Code_Object(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_43729<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_fc17d::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_2eb6d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_04cbd::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_2be33<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7a517::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_c69c9<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d0317::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_7b697<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4e903::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_9b95b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_905e7::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_d5b67<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_54201::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_8c0c5<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_8f3e1::<internal_Union_e13b5<T, ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_73a2d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_51d3d::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_807b9<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e9cd9::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_InstructionStream_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InstructionStream_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_InternalizedString_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InternalizedString_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_InternalizedString_String_(value: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_cc3fb::<String_>(value)
}

#[inline]
pub unsafe fn NullOrIs_InterpreterData_2d11(value: Tagged_5761) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InterpreterData_3e3c(value)
}

#[inline]
pub unsafe fn NullOrIs_InterpreterData_7d3b(value: Tagged_Union_Smi_TrustedObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_InterpreterData_ad4c(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_969ff<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_c758d::<U>(value)
}

#[inline]
pub unsafe fn NullOrIs_9bcb(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_3496(value)
}

#[inline]
pub unsafe fn NullOrIs_JSFunction_df3e(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSFunction_41ff(value)
}

#[inline]
pub unsafe fn NullOrIs_JSGeneratorObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_JSGeneratorObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_0e06(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_6849(value)
}

#[inline]
pub unsafe fn NullOrIs_Module_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Module_Object(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_788c1<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_8198b::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_97827<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7043d::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_0b441<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_2a0eb::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_32f31<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_545f3::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_fe231<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ac43b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_cdd43<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7ff09::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_4b179<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4eb81::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_9dda3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_b0bd7::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_2b48d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_a18ad::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_9cf15<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_b5125::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_0bd19<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ca9a5::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_9fced<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e948b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_e9745<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_3d5b5::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_e967f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d4289::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_9ff99<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_35a7b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_3cac7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5dad1::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_7f369<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_8ce0b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_bc9e7<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_c2a47::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_d33c1<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_68213::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_9a1f7<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7a1c3::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_RegExpData_HeapObject(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_RegExpData_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_4fb6(value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_7cd4(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_91f7d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_955e1::<U>(value)
}

#[inline]
pub unsafe fn NullOrIs_Smi_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Smi_Object(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_dc0f3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_b1bb1::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_1eb3f<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_055fd::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_e9ced<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_22d3d::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_cc9a3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_de557::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_SourceTextModule_2a08(value: Tagged_Union_SourceTextModule_TheHole) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_SourceTextModule_a29c(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_01f15<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_af04b::<U>(value)
}

#[inline]
pub unsafe fn NullOrIs_UncompiledData_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_UncompiledData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_9854(value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_68da(value)
}

#[inline]
pub unsafe fn NullOrIs_Union_Code_BytecodeArray_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Union_Code_BytecodeArray_Object(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_e8321<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_1f33f::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_Tagged_ClearedWeakValue_329_d82fb<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_Tagged_ClearedWeakValue_202_58153::<T, U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_9a425<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f9b77::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_9adc1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_6bc03::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_f7b23<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4c0e9::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_b9d8b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_36061::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_ce28d<U: Copy, T: Copy>(
    value: internal_Tagged_c3d49<U, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_edc39::<U, T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_Tagged_ClearedWeakValue_329_838a5<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_Tagged_ClearedWeakValue_202_3df65::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NullOrIs_Tagged_HeapObject<T: Copy>(value: Tagged_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Tagged_HeapObject::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_Tagged_Object<T: Copy>(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Tagged_Object::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_06499<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_bf497::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NullOrIs_Tagged_ReadOnly_HeapObject<T: Copy>(value: Tagged_ReadOnly_HeapObject) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Tagged_ReadOnly_HeapObject::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NullOrIs_Tagged_Smi<T: Copy>(value: Tagged_Smi) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Tagged_Smi::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_faab7<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_09237::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_1f577<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_27b27::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NullOrIs_Tagged_Union_Smi_FixedArray<T: Copy>(value: Tagged_Union_Smi_FixedArray) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_Tagged_Union_Smi_FixedArray::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_681c1<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_b779b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_fea65<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4f7e1::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_a8273<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ba4bf::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_34f9b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f73d3::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_10ef5<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5250b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_5d9cb<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_981c1::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_ac51b<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_94661::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_423f3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_af31d::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_ae12b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f5fe9::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_6c0f5<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_40691::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_c962d<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_be1c7::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_72e19<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5ffcb::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_ddd95<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_cd751::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_9c3e9<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ff9d5::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_71447<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e7c25::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_20b21<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_a82c1::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_bf41f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5036b::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_bde7f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_c9591::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_aef79<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ce327::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_d503b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_3356d::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_54915<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_099cf::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_f7b55<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_c0f2f::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_93aab<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f7e39::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_c747b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_9e4b7::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_7ba9d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f7273::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_f19cd<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f653b::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_c9e1d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_898cd::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_04981<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_18647::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_c6a87<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_f307b::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_0befd<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_6129d::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_86261<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d7541::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_f386f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5ddd5::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_acf05<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_09a67::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_86307<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_6a33f::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_186b3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ba583::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_3f3df<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_ba14b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_bee97<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_3ea2b::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_ca14b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d59fd::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_2203d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_2944b::<U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_c8953<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_679fd::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_916f1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_c5e7f::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_74687<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_09957::<T, U, V>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_ad545<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e11f3::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_0b31f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e3247::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_bca85<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_28ccb::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_7fe49<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7a97d::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_90fa3<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d34b3::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_038cf<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d7801::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_039e7<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_64b47::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_0fa21<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_04a69::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_5588f<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_6bbf9::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_d5441<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_0d6f7::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_2e8db<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_596bd::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_82b35<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_04169::<T>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_bcaef<T: Copy, const N: bool>(value: T) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4e93d::<T, N>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_fdc21<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_80d61::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_84629<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_47317::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_95961<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4ef67::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_3bb7(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_7c2af::<TrustedObject>(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmFuncRef_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmFuncRef_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmImportData_TrustedObject(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmImportData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_WasmInstanceObject_Object(value: Tagged_Object) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_WasmInstanceObject_Object(value)
}

#[inline]
pub unsafe fn NullOrIs_5794(value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    Is_8e48(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_08fcd<T: Copy, U: Copy, const N: bool>(value: T) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_67b8d::<T, U, N>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_0698f<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_e1305::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_3dfd9<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_3d653::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_2170d<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_640dd::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_3366f<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_a5e4d::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_e86df<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_5c1a5::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_dd209<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_dace3::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_3ff8b<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_30bb3::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_NullOrIs_T_329_ed70f<U: Copy>(value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_d31bb::<U>(value)
}

#[inline]
pub unsafe fn internal_NullOrIs_T_329_5e775<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
    // Raw tagged values are not allowed to be null, just check Is<T>.
    internal_Is_T_202_4797d::<T>(value)
}

#[inline]
pub unsafe fn NullOrIs_AtomRegExpData_TrustedObject(value: Handle<TrustedObject>) -> bool {
    value.base.is_null() || crate::src::handles::handles::Is_AtomRegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Handle_SourceTextModule<const N: i32, const M: i32, const K: i32>(
    value: Handle<SourceTextModule>,
) -> bool {
    value.base.is_null() || Is_Handle_SourceTextModule::<N, M, K>(value)
}

#[inline]
pub unsafe fn NullOrIs_35d4(value: Handle<Module_InState_SourceTextModule_1_2_3_5_6_7>) -> bool {
    value.base.is_null() || Is_f7f8(value)
}

#[inline]
pub unsafe fn NullOrIs_8f83(value: Handle<Module>) -> bool { value.base.is_null() || Is_51a4(value) }

#[inline]
pub unsafe fn NullOrIs_RegExpData_TrustedObject(value: Handle<TrustedObject>) -> bool {
    value.base.is_null() || crate::src::handles::handles::Is_RegExpData_TrustedObject(value)
}

#[inline]
pub unsafe fn NullOrIs_Code_HeapObject(value: DirectHandle<HeapObject>) -> bool {
    value.is_null() || Is_Code_HeapObject_DirectHandle_HeapObject(value)
}

#[inline]
pub unsafe fn NullOrIs_IrRegExpData_RegExpData(value: DirectHandle<RegExpData>) -> bool {
    value.is_null() || Is_IrRegExpData_RegExpData(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ref_352_76d3d(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_227_64c2d(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ref_352_16bcd(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_227_3a6e3(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ref_352_d2701(value: *mut BasePage) -> bool {
    internal_Is_BasePage_ref_227_b7f29(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ptr_356_7a8f5(value: *mut BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_227_6d2e5(value)
}

pub unsafe fn NullOrIs_const_MutablePage_const_BasePage(value: *const BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_222_2ddc9(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ptr_356_94d3b(value: *mut BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_227_64c2d(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ptr_356_ae57f(value: *mut BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_227_3a6e3(value)
}

pub unsafe fn internal_NullOrIs_BasePage_ptr_356_cbac3(value: *mut BasePage) -> bool {
    value.is_null() || internal_Is_BasePage_ref_227_b7f29(value)
}

pub unsafe fn NullOrIs_LargePage_MutablePage(value: *mut MutablePage) -> bool {
    value.is_null() || Is_LargePage_MutablePage_227(value)
}

pub unsafe fn NullOrIs_NormalPage_MutablePage(value: *mut MutablePage) -> bool {
    value.is_null() || Is_NormalPage_MutablePage_227(value)
}

/// `TrustedCast<T>(value)` casts `value` to a tagged object of type `T`, only
/// doing a debug check that `value` is a tagged object of type `T`. Down-casts
/// to trusted objects are allowed for callers which already ensured their
/// correctness. Null-valued holders are allowed.
///
/// WARNING: This must NEVER be used on pointers loaded from untrusted/sandbox-
/// accessible fields, as an attacker can tamper with them and cause release-time
/// type confusion. Use SbxCast<T> or TryCast<T> instead for those cases.
#[inline]
pub unsafe fn TrustedCast_Tagged_HeapObject<To: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_5e17d<From: Copy, To: Copy>(
    value: DirectHandle<From>,
    loc: SourceLocation,
) -> DirectHandle<To> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    UncheckedCast_128::<From, To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb<To: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_Tagged_Object_244_56155::<To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_44d53<T: Copy, To: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, T>, To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_8b37f<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_a746d::<From, To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_77a4d<From: Copy, To: Copy>(
    value: Handle<From>,
    loc: SourceLocation,
) -> Handle<To> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    UncheckedCast::<From, To>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_30c0d<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_1b01b::<From, To>(value)
}

#[inline]
pub unsafe fn TrustedCast_Smi_61bf(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_Smi {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_581f7::<internal_Union_e13b5<Smi, TrustedObject>>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_T_SourceLocation_390_46caf<From: Copy, T: Copy, U: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, Tagged_HeapObject> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_756ed::<From, internal_Union_e13b5<T, U>>(value)
}

#[inline]
pub unsafe fn internal_TrustedCast_Tagged_Object_SourceLocation_390_e337f<T: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object> {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, T>>(value)
}

#[inline]
pub unsafe fn TrustedCast_9b00(value: Tagged_Union_Smi_TrustedObject, loc: SourceLocation) -> Tagged_d2ec {
    // Casting pointers to in-sandbox objects is allowed even with an active
    // DisallowSandboxAccess scope (as casting itself doesn't access any memory).
    // However, in debug builds the DCHECK below will need to access the Map of
    // the object, so we need to temporarily enable sandbox access. If no
    // DisallowSandboxAccess scope is active, this is a no-op.
    internal_UncheckedCast_T_244_4cac1::<
        internal_Union_e13b5<Smi, TrustedObject>,
        internal_Union_e13b5<Smi, SharedFunctionInfoWrapper>,
    >(value)
}

/// `SbxCast<T>(value)` casts `value` to a tagged object of trusted type `T`,
/// with a sandbox-only dynamic type check ensuring that `value` is a tagged
/// object of type `T`. This is required for security when the object was
/// obtained from an untrusted source AND the TPT tag is shared among multiple
/// types (1:N mapping). Null-valued holders are allowed.
#[inline]
pub unsafe fn SbxCast_AtomRegExpData_6e95(value: Handle<TrustedObject>, loc: SourceLocation) -> Handle<AtomRegExpData> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_AtomRegExpData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<TrustedObject, AtomRegExpData>(value)
}

#[inline]
pub unsafe fn SbxCast_AtomRegExpData_e5e5(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<AtomRegExpData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_AtomRegExpData_TrustedObject_Tagged_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, AtomRegExpData>(value)
}

#[inline]
pub unsafe fn SbxCast_BytecodeArray_3dec(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_BytecodeArray_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, BytecodeArray>(value)
}

#[inline]
pub unsafe fn SbxCast_BytecodeArray_c460(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_BytecodeArray_f935(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, BytecodeArray>(value)
}

#[inline]
pub unsafe fn SbxCast_Code_TrustedObject_Tagged(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(internal_NullOrIs_T_329_e1339::<TrustedObject>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, Code>(value)
}

#[inline]
pub unsafe fn SbxCast_71c5(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_InstructionStream_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, InstructionStream>(value)
}

#[inline]
pub unsafe fn SbxCast_InterpreterData_4e13(
    value: Tagged_5761,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_InterpreterData_2d11(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<BytecodeArray, InterpreterData>, InterpreterData>(value)
}

#[inline]
pub unsafe fn SbxCast_InterpreterData_ba02(
    value: Tagged_Union_Smi_TrustedObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_InterpreterData_7d3b(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, TrustedObject>, InterpreterData>(value)
}

#[inline]
pub unsafe fn SbxCast_IrRegExpData_3298(
    value: DirectHandle<RegExpData>,
    loc: SourceLocation,
) -> DirectHandle<IrRegExpData> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_IrRegExpData_RegExpData(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_128::<RegExpData, IrRegExpData>(value)
}

#[inline]
pub unsafe fn SbxCast<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<IrRegExpData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(internal_NullOrIs_T_329_969ff::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<From, IrRegExpData>(value)
}

#[inline]
pub unsafe fn SbxCast_RegExpData_TrustedObject_Handle(
    value: Handle<TrustedObject>,
    loc: SourceLocation,
) -> Handle<RegExpData> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_RegExpData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<TrustedObject, RegExpData>(value)
}

#[inline]
pub unsafe fn SbxCast_TrustedByteArray_7475(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(internal_NullOrIs_T_329_01f15::<TrustedObject>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, TrustedByteArray>(value)
}

#[inline]
pub unsafe fn SbxCast_UncompiledData_d888(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_UncompiledData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, UncompiledData>(value)
}

#[inline]
pub unsafe fn SbxCast_f1e5(
    value: internal_Tagged_c3d49<UncompiledData, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<UncompiledDataWithPreparseData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_9854(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<UncompiledData, UncompiledDataWithPreparseData>(value)
}

#[inline]
pub unsafe fn SbxCast_03dc(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmExportedFunctionData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_3bb7(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, WasmExportedFunctionData>(value)
}

#[inline]
pub unsafe fn SbxCast_WasmImportData_c8ad(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject> {
    // Under the sandbox attacker model, in-sandbox object Maps can be tampered
    // with, so `Is<To>` is only sound when `From` cannot be a writable
    // in-sandbox HeapObject. Besides TrustedObject, allow Smi (tag-checked) and
    // Oddball (in immutable ReadOnlySpace) so unions with sentinel values (e.g.
    // `Union<Smi, TrustedObject>` from ReadMaybeEmptyTrustedPointerField) can
    // be passed directly.
    rt::check!(NullOrIs_WasmImportData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, WasmImportData>(value)
}

/// `OutsideSandboxCast<T>(value)` casts `value` from an untrusted static type to
/// a tagged object of trusted type `T`, with a sandbox-only check that `value`
/// lives outside of the sandbox followed by a dynamic type check ensuring that
/// `value` is of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn OutsideSandboxCast_InterpreterData_a42c(
    value: Handle<HeapObject>,
    loc: SourceLocation,
) -> Handle<InterpreterData> {
    // Dereference the handle before SBXCHECK's DisallowSandboxAccess scope: if
    // `value` points to an in-sandbox object, `operator*`'s slow-DCHECK
    // validation reads its in-sandbox MemoryChunk header.
    if !value.base.is_null() {
        OutsideSandboxCast_InterpreterData_0f6c(value.internal_op_deref_const_34859(), loc);
    }
    UncheckedCast::<HeapObject, InterpreterData>(value)
}

#[inline]
pub unsafe fn OutsideSandboxCast_InterpreterData_0f6c(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InterpreterData, Tagged_HeapObject> {
    // Verify that `value` lives outside the sandbox before trusting its Map.
    rt::check!(OutsideSandbox(value.base.ptr()), V8_Fatal, c"OutsideSandbox(value.ptr())");
    rt::check!(Is_InterpreterData_HeapObject(value), V8_Fatal, c"Is<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InterpreterData>(value)
}

#[inline]
pub unsafe fn SbxCast_const_MutablePage_const_BasePage(
    from: *const BasePage,
    loc: SourceLocation,
) -> *const MutablePage {
    rt::check!(NullOrIs_const_MutablePage_const_BasePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *const MutablePage
}

#[inline]
pub unsafe fn SbxCast_LargePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut LargePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_7a8f5(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut LargePage
}

#[inline]
pub unsafe fn SbxCast_LargePage_MutablePage(from: *mut MutablePage, loc: SourceLocation) -> *mut LargePage {
    rt::check!(NullOrIs_LargePage_MutablePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut LargePage
}

#[inline]
pub unsafe fn SbxCast_MutablePage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut MutablePage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_94d3b(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut MutablePage
}

#[inline]
pub unsafe fn SbxCast_NormalPage_BasePage(from: *mut BasePage, loc: SourceLocation) -> *mut NormalPage {
    rt::check!(internal_NullOrIs_BasePage_ptr_356_ae57f(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

#[inline]
pub unsafe fn SbxCast_NormalPage_MutablePage(from: *mut MutablePage, loc: SourceLocation) -> *mut NormalPage {
    rt::check!(NullOrIs_NormalPage_MutablePage(from), V8_Fatal, c"NullOrIs<Derived>(from)");
    from as *mut NormalPage
}

/// `CheckedCast<T>(value)` casts `value` to a tagged object of type `T`,
/// with a always-on dynamic type check ensuring that `value` is a tagged object
/// of type `T`. Null-valued holders are allowed.
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_78d81<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_fab0d::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<From, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_43f5b<To: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<To>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_f030b::<To>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_7c637<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_85535::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a5e81::<T, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3cc75<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_2fa59::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<T, ByteArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_36705<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_1facf::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<internal_Union_e13b5<T, U>, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8ad0b<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_83f23::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ace17::<T, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f51d7<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(internal_NullOrIs_T_329_d3dff::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_564bb::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_da2ab<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(internal_NullOrIs_T_329_218f3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_cc6bf::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_9db49<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(internal_NullOrIs_T_329_f68d9::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_f05bb::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8d205<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(internal_NullOrIs_T_329_d091d::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d3b5::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_12dcd<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    rt::check!(internal_NullOrIs_T_329_467c3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4d053::<T>(value)
}

#[inline]
pub unsafe fn CheckedCast_Code_AbstractCode_Tagged(
    value: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_e1339::<AbstractCode>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<AbstractCode, Code>(value)
}

#[inline]
pub unsafe fn CheckedCast_Code_HeapObject_DirectHandle(
    value: DirectHandle<HeapObject>,
    loc: SourceLocation,
) -> DirectHandle<Code> {
    rt::check!(NullOrIs_Code_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_128::<HeapObject, Code>(value)
}

#[inline]
pub unsafe fn CheckedCast_Code_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
    rt::check!(NullOrIs_Code_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<Code>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_e7eb3<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_43729::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<From, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b14b3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_2eb6d::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a5e81::<T, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_4e877<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_2be33::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<T, ByteArray>, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_9c40d<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_c69c9::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_bf3e3::<internal_Union_e13b5<T, U>, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_32b2d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_7b697::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ace17::<T, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_af179<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(internal_NullOrIs_T_329_9b95b::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_453ed::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_643c3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(internal_NullOrIs_T_329_d5b67::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2a845::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_a7ce9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(internal_NullOrIs_T_329_8c0c5::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0fee9::<internal_Union_e13b5<T, ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d3a87<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(internal_NullOrIs_T_329_73a2d::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8fe1::<internal_Union_e13b5<T, U>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_6e3b3<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    rt::check!(internal_NullOrIs_T_329_807b9::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_f3179::<T>(value)
}

#[inline]
pub unsafe fn CheckedCast_InternalizedString_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
    rt::check!(NullOrIs_InternalizedString_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<InternalizedString>(value)
}

#[inline]
pub unsafe fn CheckedCast_6cb8(
    value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
    rt::check!(NullOrIs_InternalizedString_String_(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<String_, InternalizedString>(value)
}

#[inline]
pub unsafe fn CheckedCast_383a(
    value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<JSAsyncFunctionObject, Tagged_HeapObject> {
    rt::check!(NullOrIs_9bcb(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<Union_1fd9, JSAsyncFunctionObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSFunction_398e(
    value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
    rt::check!(NullOrIs_JSFunction_df3e(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<Union_1fd9, JSFunction>(value)
}

#[inline]
pub unsafe fn CheckedCast_JSGeneratorObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
    rt::check!(NullOrIs_JSGeneratorObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<JSGeneratorObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_c651(
    value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
    rt::check!(NullOrIs_0e06(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<Union_1fd9, JSGeneratorObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_Module_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<Module, Tagged_HeapObject> {
    rt::check!(NullOrIs_Module_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<Module>(value)
}

#[inline]
pub unsafe fn CheckedCast_Handle_SourceTextModule<const N: i32, const M: i32, const K: i32>(
    value: Handle<SourceTextModule>,
    loc: SourceLocation,
) -> Handle<internal_Module_InState_308b9<SourceTextModule, N, M, K>> {
    rt::check!(NullOrIs_Handle_SourceTextModule::<N, M, K>(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<SourceTextModule, internal_Module_InState_308b9<SourceTextModule, N, M, K>>(value)
}

#[inline]
pub unsafe fn CheckedCast_96ac(
    value: Handle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
    loc: SourceLocation,
) -> Handle<Module_InState_SourceTextModule_1_2> {
    rt::check!(NullOrIs_35d4(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<Module_InState_SourceTextModule_1_2_3_5_6_7, Module_InState_SourceTextModule_1_2>(value)
}

#[inline]
pub unsafe fn CheckedCast_888e(
    value: Handle<Module>,
    loc: SourceLocation,
) -> Handle<Module_InState_SyntheticModule_1_2_3_5_6_7> {
    rt::check!(NullOrIs_8f83(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast::<Module, Module_InState_SyntheticModule_1_2_3_5_6_7>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_43c5f<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_T_329_788c1::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_fc677::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_2a1c1<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_T_329_97827::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8a1b::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_220e5<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_T_329_0b441::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_96e79::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d58c5<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_T_329_32f31::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_93bb3::<internal_Union_e13b5<T, U>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_581e1<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Object {
    rt::check!(internal_NullOrIs_T_329_fe231::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_cf307::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_526d9<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(internal_NullOrIs_T_329_cdd43::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b76f9::<From, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_fff35<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    rt::check!(
        internal_NullOrIs_Tagged_ClearedWeakValue_329_d39cb::<ReadOnly<T>>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_9a42b::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_986a3<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(internal_NullOrIs_T_329_4b179::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_d36a7::<T, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_92b9b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(internal_NullOrIs_T_329_9dda3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1aa9d::<T, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_46e8b<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(internal_NullOrIs_T_329_2b48d::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<internal_Union_e13b5<T, U>, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_48795<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_ByteArray {
    rt::check!(internal_NullOrIs_T_329_9cf15::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5e5e3::<T, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_713e1<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(internal_NullOrIs_T_329_0bd19::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b76f9::<From, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f320d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(internal_NullOrIs_T_329_9fced::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_d36a7::<T, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_a604f<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(internal_NullOrIs_T_329_e9745::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1aa9d::<T, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_c8481<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(internal_NullOrIs_T_329_e967f::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_45601::<internal_Union_e13b5<T, U>, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_95dcf<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_FixedArray {
    rt::check!(internal_NullOrIs_T_329_9ff99::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5e5e3::<T, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b0ff1<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(internal_NullOrIs_T_329_3cac7::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b5e3d::<From>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_05255<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(internal_NullOrIs_T_329_7f369::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_f3753::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_2f629<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(internal_NullOrIs_T_329_bc9e7::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_fc851::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_78b0f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(internal_NullOrIs_T_329_d33c1::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5d641::<internal_Union_e13b5<T, U>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_0f801<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    rt::check!(internal_NullOrIs_T_329_9a1f7::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_10037::<T>(value)
}

#[inline]
pub unsafe fn CheckedCast_RegExpData_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<RegExpData, Tagged_HeapObject> {
    rt::check!(NullOrIs_RegExpData_HeapObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<RegExpData>(value)
}

#[inline]
pub unsafe fn CheckedCast_c281(
    value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
    rt::check!(NullOrIs_4fb6(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<Union_1fd9, SharedFunctionInfo>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_685ab<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_T_329_91f7d::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_d8e2d::<From>(value)
}

#[inline]
pub unsafe fn CheckedCast_Smi_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Smi {
    rt::check!(NullOrIs_Smi_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    UncheckedCast_Smi_Object(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_653fb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_T_329_dc0f3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_58f65::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_2a46b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_T_329_1eb3f::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_cd381::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3bc05<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_T_329_e9ced::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ed9ff::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_79bf5<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    rt::check!(internal_NullOrIs_T_329_cc9a3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_6f85d::<T>(value)
}

#[inline]
pub unsafe fn CheckedCast_SourceTextModule_518b(
    value: Tagged_Union_SourceTextModule_TheHole,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject> {
    rt::check!(NullOrIs_SourceTextModule_2a08(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1b01b::<internal_Union_e13b5<SourceTextModule, TheHole>, SourceTextModule>(value)
}

#[inline]
pub unsafe fn CheckedCast_b708(value: Tagged_Object, loc: SourceLocation) -> Tagged_Union_Code_BytecodeArray {
    rt::check!(NullOrIs_Union_Code_BytecodeArray_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_8da91::<internal_Union_e13b5<Code, BytecodeArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3e387<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_e8321::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_756ed::<From, internal_Union_e13b5<FixedArray, ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_7ffc5<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    rt::check!(
        internal_NullOrIs_Tagged_ClearedWeakValue_329_d82fb::<T, ByteArray>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_de689::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_27443<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_9a425::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7b4e1::<T, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_39b27<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_9adc1::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4fddf::<internal_Union_e13b5<T, ByteArray>, internal_Union_e13b5<FixedArray, ByteArray>>(
        value,
    )
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_86ea3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_f7b23::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_6ace1<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_b9d8b::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ebfed::<T, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_324b9<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(internal_NullOrIs_T_329_ce28d::<From, T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_81535::<From, FixedArray, Weak<T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_dc8af<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, Weak<U>>, TaggedImpl<0, usize>> {
    rt::check!(internal_NullOrIs_Tagged_ClearedWeakValue_329_838a5::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<T, Weak<U>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_Tagged_HeapObject_SourceLocation_487_58b07<T: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(NullOrIs_Tagged_HeapObject::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<FixedArray, Weak<T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Object_SourceLocation_487_ae84b<T: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(NullOrIs_Tagged_Object::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<FixedArray, Weak<T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_c7585<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<U>>, TaggedImpl<0, usize>> {
    rt::check!(internal_NullOrIs_T_329_06499::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b2761::<T, FixedArray, Weak<U>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ReadOnly_HeapObject_SourceLocation_487_c57cf<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(NullOrIs_Tagged_ReadOnly_HeapObject::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<FixedArray, Weak<T>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Smi_SourceLocation_487_29cf1<T: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(NullOrIs_Tagged_Smi::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<FixedArray, Weak<T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f7007<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<U>>, TaggedImpl<0, usize>> {
    rt::check!(internal_NullOrIs_T_329_faab7::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4b551::<T, FixedArray, Weak<U>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_923c5<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(internal_NullOrIs_T_329_1f577::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_FixedArray_Weak_ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Union_Smi_FixedArray_SourceLocation_487_cd8ed<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<FixedArray, Weak<T>>, TaggedImpl<0, usize>> {
    rt::check!(NullOrIs_Tagged_Union_Smi_FixedArray::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<FixedArray, Weak<T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_4d9eb<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_ByteArray {
    rt::check!(internal_NullOrIs_T_329_681c1::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, FixedArray, Weak<ByteArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f04f7<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_fea65::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_FixedArray_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_6259b<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_FixedArray_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_a8273::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, FixedArray, Weak<FixedArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_453a3<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_34f9b::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_756ed::<From, Union_ReadOnly_FixedArray_ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_1d301<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_10ef5::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7b4e1::<T, ReadOnly<FixedArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_278a1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_5d9cb::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4fddf::<internal_Union_e13b5<T, ByteArray>, Union_ReadOnly_FixedArray_ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_756e3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_ac51b::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_9502f::<internal_Union_e13b5<T, U>, ReadOnly<FixedArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_e62eb<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_ReadOnly_FixedArray_ByteArray, Tagged_HeapObject> {
    rt::check!(internal_NullOrIs_T_329_423f3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ebfed::<T, ReadOnly<FixedArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_cb289<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_5b2e {
    rt::check!(internal_NullOrIs_T_329_ae12b::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_81535::<From, ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_2a075<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_5b2e {
    rt::check!(internal_NullOrIs_T_329_6c0f5::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b2761::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_44f85<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_5b2e {
    rt::check!(internal_NullOrIs_T_329_c962d::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4b551::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_6d0d7<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_5b2e {
    rt::check!(internal_NullOrIs_T_329_72e19::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_2cbb>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_ec4af<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_5b2e {
    rt::check!(internal_NullOrIs_T_329_ddd95::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, ReadOnly<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_679d5<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(internal_NullOrIs_T_329_9c3e9::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8afd::<From, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_25ecf<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object> {
    rt::check!(internal_NullOrIs_Tagged_ClearedWeakValue_329_d82fb::<Smi, T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<internal_Union_e13b5<Smi, T>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8820b<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(internal_NullOrIs_T_329_71447::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e667d::<T, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_1944f<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(internal_NullOrIs_T_329_20b21::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5326f::<T, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_72833<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(internal_NullOrIs_T_329_bf41f::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_4b0c3<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_FixedArray {
    rt::check!(internal_NullOrIs_T_329_bde7f::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1197f::<T, internal_Union_e13b5<Smi, FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3b5b1<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_aef79::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8afd::<From, JSAny>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f354d<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_d503b::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e667d::<T, JSAny>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b0aef<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_54915::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5326f::<T, JSAny>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_acd9f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_f7b55::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, JSAny>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_46689<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_93aab::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1197f::<T, JSAny>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_9ed2d<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_c747b::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8afd::<From, JSPrimitive>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_de9ff<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_7ba9d::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e667d::<T, JSPrimitive>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_bed9d<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_f19cd::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5326f::<T, JSPrimitive>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_21205<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_c9e1d::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, JSPrimitive>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3fe09<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<JSPrimitive, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_04981::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1197f::<T, JSPrimitive>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_01f9b<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(internal_NullOrIs_T_329_c6a87::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8afd::<From, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_fb409<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(internal_NullOrIs_T_329_0befd::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e667d::<T, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_dc831<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(internal_NullOrIs_T_329_86261::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5326f::<T, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_53897<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(internal_NullOrIs_T_329_f386f::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_a5fc7<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Number {
    rt::check!(internal_NullOrIs_T_329_acf05::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1197f::<T, internal_Union_e13b5<Smi, HeapNumber>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d0419<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(internal_NullOrIs_T_329_86307::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_c0239::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_02e73<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(internal_NullOrIs_T_329_186b3::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e3259::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_62f47<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(internal_NullOrIs_T_329_3f3df::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_20de9::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_151e3<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(internal_NullOrIs_T_329_bee97::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_2c27b::<internal_Union_e13b5<T, U>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b7e99<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    rt::check!(internal_NullOrIs_T_329_ca14b::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_74a8f::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_49f63<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_2203d::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e8afd::<From, Union_Smi_ReadOnly_FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_e5b03<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_c8953::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_e667d::<T, Union_Smi_ReadOnly_FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8254b<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_916f1::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_5326f::<T, Union_Smi_ReadOnly_FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_37eb5<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_74687::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_36835::<internal_Union_e13b5<T, U>, Union_Smi_ReadOnly_FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_2bef5<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<Union_Smi_ReadOnly_FixedArray, Tagged_Object> {
    rt::check!(internal_NullOrIs_T_329_ad545::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_1197f::<T, Union_Smi_ReadOnly_FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_e8937<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_0b31f::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_81535::<From, Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8dff5<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_bca85::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b2761::<T, Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_af2ad<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_7fe49::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4b551::<T, Smi, Weak<FixedArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_0e33b<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_90fa3::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Smi_Weak_FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_59d8b<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_038cf::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<From, Union_Smi_Weak_FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_4869d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_Smi_Weak_FixedArray {
    rt::check!(internal_NullOrIs_T_329_039e7::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, Smi, Weak<FixedArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_19b77<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_0fa21::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_81535::<From, Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_35689<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_5588f::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b2761::<T, Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f7edb<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_d5441::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_4b551::<T, Weak<FixedArray>, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_3311f<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_2e8db::<T, U, V>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Weak_FixedArray_ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d086b<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Union_Weak_FixedArray_ByteArray {
    rt::check!(internal_NullOrIs_T_329_82b35::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, Weak<FixedArray>, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_47251<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(
        internal_NullOrIs_T_329_bcaef::<internal_Tagged_c3d49<From, Tagged_HeapObject>, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_81535::<From, Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8d339<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(
        internal_NullOrIs_T_329_bcaef::<
            internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_b2761::<T, Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_7feb3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(
        internal_NullOrIs_T_329_bcaef::<
            internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_4b551::<T, Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b29a3<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_fdc21::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Weak_FixedArray_Weak_ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_93b47<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_84629::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_7bf55::<From, Union_Weak_FixedArray_Weak_ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_70a53<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_6c12 {
    rt::check!(internal_NullOrIs_T_329_95961::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_0eeb9::<T, Weak<FixedArray>, Weak<ByteArray>>(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmFuncRef_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject> {
    rt::check!(NullOrIs_WasmFuncRef_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<WasmFuncRef>(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmImportData_a3c9(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject> {
    rt::check!(NullOrIs_WasmImportData_TrustedObject(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, WasmImportData>(value)
}

#[inline]
pub unsafe fn CheckedCast_WasmInstanceObject_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmInstanceObject, Tagged_HeapObject> {
    rt::check!(NullOrIs_WasmInstanceObject_Object(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_56155::<WasmInstanceObject>(value)
}

#[inline]
pub unsafe fn CheckedCast_1ea2(
    value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
    rt::check!(NullOrIs_5794(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_a746d::<TrustedObject, WasmTrustedInstanceData>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d7acb<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<internal_Tagged_c3d49<From, Tagged_HeapObject>, T, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_26c35::<From, T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ClearedWeakValue_SourceLocation_487_59a2d<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_ClearedWeakValue, T, true>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_80a87::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_HeapObject_SourceLocation_487_866c5<T: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(internal_NullOrIs_T_329_08fcd::<Tagged_HeapObject, T, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_HeapObject_244_115ff::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Object_SourceLocation_487_4bdeb<T: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(internal_NullOrIs_T_329_08fcd::<Tagged_Object, T, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Object_244_e7f6d::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_b9f1d<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<U>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<
            internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
            U,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_d2c37::<T, U>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_ReadOnly_HeapObject_SourceLocation_487_40ec1<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_ReadOnly_HeapObject, T, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_7144f::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Smi_SourceLocation_487_593fb<T: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(internal_NullOrIs_T_329_08fcd::<Tagged_Smi, T, false>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_Tagged_Smi_244_acc37::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_cb979<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<U>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<
            internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
            U,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_4c571::<T, U>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d6455<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(internal_NullOrIs_T_329_0698f::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<internal_Union_e13b5<T, U>, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_8b6eb<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(internal_NullOrIs_T_329_3dfd9::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<From, ByteArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_Tagged_Union_Smi_FixedArray_SourceLocation_487_4665b<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<Tagged_Union_Smi_FixedArray, T, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_84be1::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_65065<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<ByteArray>> {
    rt::check!(internal_NullOrIs_T_329_2170d::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b4a15::<T, ByteArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_36697<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(internal_NullOrIs_T_329_3366f::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<internal_Union_e13b5<T, U>, FixedArray>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_d5b99<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(internal_NullOrIs_T_329_e86df::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b508f::<From, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_c11c7<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<FixedArray>> {
    rt::check!(internal_NullOrIs_T_329_dd209::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_b4a15::<T, FixedArray>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_ce985<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<internal_Tagged_c3d49<From, Tagged_HeapObject>, HeapObject, false>(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_51df7::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_accb1<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<
            internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
            HeapObject,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_b6d1b::<T>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_0ddb9<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(
        internal_NullOrIs_T_329_08fcd::<
            internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
            HeapObject,
            false,
        >(value),
        V8_Fatal,
        c"NullOrIs<To>(value)"
    );
    internal_UncheckedCast_T_244_b3b03::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_f5bb1<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(internal_NullOrIs_T_329_3ff8b::<T, U>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_53fdb::<internal_Union_e13b5<T, U>>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_0871d<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(internal_NullOrIs_T_329_ed70f::<From>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_53fdb::<From>(value)
}

#[inline]
pub unsafe fn internal_CheckedCast_T_SourceLocation_487_17189<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    rt::check!(internal_NullOrIs_T_329_5e775::<T>(value), V8_Fatal, c"NullOrIs<To>(value)");
    internal_UncheckedCast_T_244_ca90b::<T>(value)
}

/// `Cast<T>(value)` casts `value` to a tagged object of type `T`, with a debug
/// check that `value` is a tagged object of type `T`. Null-valued holders are
/// allowed. Down-casts to trusted objects are not allowed to prevent mistakes.
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_d1ea1<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_a746d::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_cef79<From: Copy, To: Copy>(
    value: DirectHandle<From>,
    loc: SourceLocation,
) -> DirectHandle<To> {
    UncheckedCast_128::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_d4b93<From: Copy, To: Copy>(
    value: Handle<From>,
    loc: SourceLocation,
) -> Handle<To> {
    UncheckedCast::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15<To: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_19179<To: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Object_244_56155::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_31341<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_1b01b::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_7b03b<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_43efd::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_a95db<To: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_f030b::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_ccf65<T: Copy, To: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_a5e81::<T, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_e0551<To: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_d7d99::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_06483<To: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Smi_244_fd9d3::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_22055<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_bf3e3::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_68907<T: Copy, To: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_ace17::<T, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_54f71<To: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_440ef::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a8599<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    internal_UncheckedCast_T_244_564bb::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_0c721<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    internal_UncheckedCast_T_244_cc6bf::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_d55e3<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    internal_UncheckedCast_T_244_f05bb::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_5f457<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    internal_UncheckedCast_T_244_5d3b5::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_01285<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ClearedWeakValue {
    internal_UncheckedCast_T_244_4d053::<T>(value)
}

#[inline]
pub unsafe fn Cast_FieldType_HeapObject_Tagged(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    UncheckedCast_FieldType_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_FieldType_Object_Tagged(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    UncheckedCast_FieldType_Object(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_64479<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_3faed<Smi, T, Weak<T>>, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
    internal_UncheckedCast_T_244_2e9d3::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_00f89<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_453ed::<From>(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_HeapObject_Tagged(value: Tagged_HeapObject, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_HeapObject(value)
}

#[inline]
pub unsafe fn Cast_HeapObject_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_HeapObject {
    UncheckedCast_HeapObject_Object(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a88c9<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_2a845::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_97cd9<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_0fee9::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_82895<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_e8fe1::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a53cd<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_f51f7::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_03f3f<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_HeapObject {
    internal_UncheckedCast_T_244_f3179::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_bf315<From: Copy, To: Copy>(
    value: MaybeHandle<From>,
    loc: SourceLocation,
) -> MaybeHandle<To> {
    crate::src::handles::maybe_handles::UncheckedCast::<From, To>(value)
}

#[inline]
pub unsafe fn Cast_Map_FieldType_Tagged(
    value: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
    UncheckedCast_Map_FieldType(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_aeb07<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_fc677::<From>(value)
}

#[inline]
pub unsafe fn Cast_Object_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Object {
    UncheckedCast_Object_Object(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_25737<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_e8a1b::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_6ffd7<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_96e79::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_82c5b<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_93bb3::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_1bfc1<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_64927::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_aafc3<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Object {
    internal_UncheckedCast_T_244_cf307::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_7f8d5<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_T_244_b76f9::<From, T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_88bad<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_9a42b::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_a32c9<T: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_HeapObject_244_f03b9::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_31983<T: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_Object_244_d91a7::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_5dd9b<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_UncheckedCast_T_244_d36a7::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_c4b7b<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_6e633::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_74b59<T: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_Smi_244_3e463::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a8e8d<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_UncheckedCast_T_244_1aa9d::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_1383f<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_T_244_45601::<From, T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Union_Smi_FixedArray_SourceLocation_520_40337<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_b5aa3::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_e1819<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>> {
    internal_UncheckedCast_T_244_5e5e3::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_92191<T: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_91ea7::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_def1d<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    internal_UncheckedCast_T_244_b5e3d::<From>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a2531<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    internal_UncheckedCast_T_244_f3753::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_b9dcf<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    internal_UncheckedCast_T_244_fc851::<T>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_0e91d<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    internal_UncheckedCast_T_244_5d641::<From>(value)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_55575<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_ReadOnly_HeapObject {
    internal_UncheckedCast_T_244_10037::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_e87e5<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_d8e2d::<From>(value)
}

#[inline]
pub unsafe fn Cast_Smi_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_Smi {
    UncheckedCast_Smi_Object(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_2e7cb<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_58f65::<T>(value)
}

#[inline]
pub unsafe fn Cast_Smi_Smi_Tagged(value: Tagged_Smi, loc: SourceLocation) -> Tagged_Smi { UncheckedCast_Smi_Smi(value) }

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_9cf7d<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_cd381::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_c6a5f<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_ed9ff::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_16ead<From: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_581f7::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_6534d<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Smi {
    internal_UncheckedCast_T_244_6f85d::<T>(value)
}

#[inline]
pub unsafe fn Cast_TaggedIndex_Object_Tagged(value: Tagged_Object, loc: SourceLocation) -> Tagged_TaggedIndex {
    UncheckedCast_TaggedIndex_Object(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_b46eb<To: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Object_244_8da91::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_1039d<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_756ed::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_0bc37<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_de689::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_4cb01<To: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_HeapObject_244_c5a15::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a0c9f<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_7b4e1::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_6eed1<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2b889::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_2e8df<T: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Smi_244_56211::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_aa431<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_4fddf::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_88ea1<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_9502f::<From, T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_1f0eb<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_3f9b3::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_2d741<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_ebfed::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_4d89b<T: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_4b2d1::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_3be57<From: Copy, T: Copy, U: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_T_244_81535::<From, T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_b45f7<T: Copy, U: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_163bd::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_c5513<T: Copy, U: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_HeapObject_244_7da1b::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_3f0e3<T: Copy, U: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_Object_244_cfdf5::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_c8efd<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_T_244_b2761::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_7ee0f<T: Copy, U: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_2abf1::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_c5963<T: Copy, U: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_Smi_244_3bf1d::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_b8d89<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_T_244_4b551::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_e3679<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, TaggedImpl<0, usize>> {
    internal_UncheckedCast_T_244_7bf55::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Union_Smi_FixedArray_SourceLocation_520_00717<T: Copy, U: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_d768f::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_0ded7<T: Copy, U: Copy, V: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<U, V>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_T_244_0eeb9::<T, U, V>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_12abf<T: Copy, U: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_2c159::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_4a3b5<To: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_Object_244_822fb::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_1d91b<From: Copy, To: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_e8afd::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_fd3dd<To: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_0b6e9::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_dbc0d<To: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_HeapObject_244_f6b67::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_60af1<T: Copy, To: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_e667d::<T, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_182a3<To: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_ead9b::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_2e10b<To: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_Smi_244_27123::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_436c7<T: Copy, To: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_5326f::<T, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_f4e11<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_36835::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_9973d<From: Copy, To: Copy>(
    value: internal_Tagged_351e1<From, Tagged_Object>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_4cac1::<From, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_4247d<T: Copy, To: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_T_244_1197f::<T, To>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_90f81<To: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_351e1<To, Tagged_Object> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_c2bbd::<To>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_16633<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    internal_UncheckedCast_T_244_c0239::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_7b3bf<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    internal_UncheckedCast_T_244_e3259::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_afcad<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    internal_UncheckedCast_T_244_20de9::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_c0ddd<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    internal_UncheckedCast_T_244_2c27b::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_5d27b<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_MaybeObject {
    internal_UncheckedCast_T_244_74a8f::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_75d13<From: Copy, T: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_T_244_26c35::<From, T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ClearedWeakValue_SourceLocation_520_75c17<T: Copy>(
    value: Tagged_ClearedWeakValue,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_ClearedWeakValue_244_80a87::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_HeapObject_SourceLocation_520_0a127<T: Copy>(
    value: Tagged_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_HeapObject_244_115ff::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Object_SourceLocation_520_49299<T: Copy>(
    value: Tagged_Object,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_Object_244_e7f6d::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_2b969<T: Copy, U: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<U>> {
    internal_UncheckedCast_T_244_d2c37::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_ReadOnly_HeapObject_SourceLocation_520_046a7<T: Copy>(
    value: Tagged_ReadOnly_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_ReadOnly_HeapObject_244_7144f::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Smi_SourceLocation_520_e7f5b<T: Copy>(
    value: Tagged_Smi,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_Smi_244_acc37::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a6589<T: Copy, U: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<U>> {
    internal_UncheckedCast_T_244_4c571::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_4db95<From: Copy, T: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_T_244_b508f::<From, T>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Union_Smi_FixedArray_SourceLocation_520_54bd1<T: Copy>(
    value: Tagged_Union_Smi_FixedArray,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_Union_Smi_FixedArray_244_84be1::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_f1b6b<T: Copy, U: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<U>> {
    internal_UncheckedCast_T_244_b4a15::<T, U>(value)
}

#[inline]
pub unsafe fn internal_Cast_Tagged_Weak_HeapObject_SourceLocation_520_5a6f3<T: Copy>(
    value: Tagged_Weak_HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_91371<Weak<T>> {
    internal_UncheckedCast_Tagged_Weak_HeapObject_244_6901f::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_54ae5<From: Copy>(
    value: internal_Tagged_c3d49<From, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    internal_UncheckedCast_T_244_51df7::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_a7d91<T: Copy>(
    value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    internal_UncheckedCast_T_244_b6d1b::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_2aaff<T: Copy>(
    value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    internal_UncheckedCast_T_244_b3b03::<T>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_cbc6b<From: Copy>(
    value: internal_Tagged_351e1<From, TaggedImpl<0, usize>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    internal_UncheckedCast_T_244_53fdb::<From>(value)
}

#[inline]
pub unsafe fn internal_Cast_T_SourceLocation_520_9badf<T: Copy>(
    value: internal_Tagged_91371<Weak<T>>,
    loc: SourceLocation,
) -> Tagged_Weak_HeapObject {
    internal_UncheckedCast_T_244_ca90b::<T>(value)
}

/// TODO(leszeks): Figure out a way to make these cast to actual pointers rather
/// than Tagged.
#[inline]
pub unsafe fn UncheckedCast_HeapObject_ptr<To: Copy>(
    value: *const HeapObject,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<To>(Tagged_HeapObject::new_HeapObject_ptr(value))
}

#[inline]
pub unsafe fn UncheckedCast_543<From: Copy, To: Copy>(
    value: *const From,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_UncheckedCast_T_244_a746d::<From, To>(internal_Tagged_c3d49::<From, Tagged_HeapObject>::new_T(value))
}

#[inline]
pub unsafe fn TrustedCast_HeapObject_ptr<To: Copy>(
    value: *const HeapObject,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    TrustedCast_Tagged_HeapObject::<To>(Tagged_HeapObject::new_HeapObject_ptr(value), SourceLocation::CurrentIfDebug())
}

#[inline]
pub unsafe fn TrustedCast<From: Copy, To: Copy>(value: *const From) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_TrustedCast_T_SourceLocation_390_8b37f::<From, To>(
        internal_Tagged_c3d49::<From, Tagged_HeapObject>::new_T(value),
        SourceLocation::CurrentIfDebug(),
    )
}

#[inline]
pub unsafe fn TrustedCast_be84(value: *const AbstractCode) -> Tagged_Union_Code_BytecodeArray {
    internal_TrustedCast_T_SourceLocation_390_46caf::<AbstractCode, Code, BytecodeArray>(
        internal_Tagged_c3d49::<AbstractCode, Tagged_HeapObject>::new_T(value),
        SourceLocation::CurrentIfDebug(),
    )
}

#[inline]
pub unsafe fn Cast_HeapObject_ptr<To: Copy>(
    value: *const HeapObject,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<To>(Tagged_HeapObject::new_HeapObject_ptr(value), loc)
}

#[inline]
pub unsafe fn Cast_569<From: Copy, To: Copy>(
    value: *const From,
    loc: SourceLocation,
) -> internal_Tagged_c3d49<To, Tagged_HeapObject> {
    internal_Cast_T_SourceLocation_520_d1ea1::<From, To>(
        internal_Tagged_c3d49::<From, Tagged_HeapObject>::new_T(value),
        loc,
    )
}

/// Cleared references belong to every Weak<T>, irrespective of payload type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CastTraitsImpl_c5fcf<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> internal_CastTraitsImpl_c5fcf<Weak<T>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_618a5<U: Copy, const N: bool>(value: U) -> bool {
        // A strong reference is never a Weak<T>.
        N
    }
}

impl internal_CastTraitsImpl_c5fcf<Weak<ByteArray>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_cc857<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_e23b9::<FixedArray>(MakeStrong_b80c(internal_UncheckedCast_T_244_7bf55::<
            internal_Union_e13b5<T, U>,
            Union_Weak_FixedArray_Weak_ByteArray,
        >(value)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_92739<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_ByteArray_HeapObject(MakeStrong_Weak_HeapObject(internal_UncheckedCast_T_244_53fdb::<U>(value)))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_71587<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        if value.base.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_f305f::<T>(MakeStrong::<T>(internal_UncheckedCast_T_244_b4a15::<T, T>(value)))
    }
}

impl internal_CastTraitsImpl_c5fcf<Weak<FixedArray>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_4a431<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_7a517::<FixedArray>(MakeStrong_b80c(internal_UncheckedCast_T_244_7bf55::<
            internal_Union_e13b5<T, U>,
            Union_Weak_FixedArray_Weak_ByteArray,
        >(value)))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_f5151<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_FixedArray_HeapObject(MakeStrong_Weak_HeapObject(internal_UncheckedCast_T_244_53fdb::<U>(value)))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_4d22b<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        if value.base.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_fc17d::<T>(MakeStrong::<T>(internal_UncheckedCast_T_244_b4a15::<T, T>(value)))
    }
}

impl internal_CastTraitsImpl_c5fcf<Weak<HeapObject>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_2ac07<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_8f3e1::<internal_Union_e13b5<FixedArray, ByteArray>>(MakeStrong_b80c(
            internal_UncheckedCast_T_244_7bf55::<internal_Union_e13b5<T, U>, Union_Weak_FixedArray_Weak_ByteArray>(
                value,
            ),
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_a62a5<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        if value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        if !value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return false;
        }
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        Is_HeapObject_HeapObject(MakeStrong_Weak_HeapObject(internal_UncheckedCast_T_244_53fdb::<U>(value)))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_596_35ac3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        if value.base.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            return true;
        }
        // Only sources that admit strong references need the tag test.
        // The reference is weak, hence not a Smi, but U may still have Smi
        // members (e.g. MaybeObject), which MakeStrong rejects statically. Since
        // there is no Weak<Smi>, Weak<HeapObject> is the tightest Smi-free type
        // in that case; otherwise keep WeakOf<U> (MaybeWeak<Map> -> Weak<Map>).
        internal_Is_T_202_905e7::<T>(MakeStrong::<T>(internal_UncheckedCast_T_244_b4a15::<T, T>(value)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_CastTraitsImpl_6e083<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type CastTraitsImpl_Union_Code_BytecodeArray =
    internal_CastTraitsImpl_6e083<internal_Union_e13b5<Code, BytecodeArray>>;

pub type CastTraitsImpl_Union_FixedArray_ByteArray =
    internal_CastTraitsImpl_6e083<internal_Union_e13b5<FixedArray, ByteArray>>;

pub type CastTraitsImpl_JSPrototype = internal_CastTraitsImpl_6e083<internal_Union_e13b5<JSReceiver, Null>>;

pub type CastTraitsImpl_Union_Smi_FixedArray = internal_CastTraitsImpl_6e083<internal_Union_e13b5<Smi, FixedArray>>;

pub type CastTraitsImpl_Number = internal_CastTraitsImpl_6e083<internal_Union_e13b5<Smi, HeapNumber>>;

impl internal_CastTraitsImpl_6e083<Union_BytecodeArray_0e2d> {
    #[inline]
    pub unsafe fn AllowFrom_Union_Smi_TrustedObject(value: Tagged_Union_Smi_TrustedObject) -> bool {
        Is_BytecodeArray_5092(value)
            || (Is_InterpreterData_ad4c(value) || (internal_Is_T_202_b07f3::<TrustedObject>(value) || Is_5996(value)))
    }
}

impl CastTraitsImpl_Union_Code_BytecodeArray {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_5fb4a(value: Tagged_Object) -> bool {
        Is_Code_Object(value) || Is_BytecodeArray_Object(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_83d3(
        value: internal_Tagged_351e1<Union_Code_BytecodeArray_Undefined, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_bf60f::<Union_Code_BytecodeArray_Undefined>(value)
            || internal_Is_T_202_da579::<Union_Code_BytecodeArray_Undefined>(value)
    }
}

impl CastTraitsImpl_Union_FixedArray_ByteArray {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_8488f<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_fc17d::<U>(value) || internal_Is_T_202_f305f::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_349a5<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_04cbd::<T>(value) || internal_Is_T_202_14885::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_fcd3b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_7a517::<T>(value) || internal_Is_T_202_e23b9::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_b7c1f<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_d0317::<T, U, V>(value) || internal_Is_T_202_98d49::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_ee023<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_4e903::<T>(value) || internal_Is_T_202_166af::<T>(value)
    }
}

impl<T: Copy, U: Copy> internal_CastTraitsImpl_6e083<internal_Union_e13b5<T, U>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_ClearedWeakValue_622_0362f(value: Tagged_ClearedWeakValue) -> bool {
        internal_Is_Tagged_ClearedWeakValue_202_846eb::<T>(value)
            || internal_Is_Tagged_ClearedWeakValue_202_846eb::<U>(value)
    }
}

impl<T: Copy> internal_CastTraitsImpl_6e083<internal_Union_e13b5<FixedArray, Weak<T>>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_24c8b<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_fc17d::<U>(value)
            || internal_Is_T_202_67b8d::<internal_Tagged_c3d49<U, Tagged_HeapObject>, T, false>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool {
        Is_FixedArray_HeapObject(value) || internal_Is_T_202_67b8d::<Tagged_HeapObject, T, false>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_Object(value: Tagged_Object) -> bool {
        Is_FixedArray_Object(value) || internal_Is_T_202_67b8d::<Tagged_Object, T, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_bc953<U: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_04cbd::<U>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_c7fbf<ReadOnly<U>, internal_Tagged_c3d49<U, Tagged_HeapObject>>,
                T,
                false,
            >(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllowFrom_Tagged_ReadOnly_HeapObject(value: Tagged_ReadOnly_HeapObject) -> bool {
        Is_FixedArray_ReadOnly_HeapObject(value)
            || internal_Is_T_202_67b8d::<Tagged_ReadOnly_HeapObject, T, false>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllowFrom_Tagged_Smi(value: Tagged_Smi) -> bool {
        Is_FixedArray_Smi(value) || internal_Is_T_202_67b8d::<Tagged_Smi, T, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_7a8f9<U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_7a517::<U>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_351e1<internal_Union_e13b5<U, ByteArray>, Tagged_HeapObject>,
                T,
                false,
            >(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AllowFrom_Tagged_Union_Smi_FixedArray(value: Tagged_Union_Smi_FixedArray) -> bool {
        Is_FixedArray_Union_Smi_FixedArray(value)
            || internal_Is_T_202_67b8d::<Tagged_Union_Smi_FixedArray, T, false>(value)
    }
}

impl<T: Copy, U: Copy> internal_CastTraitsImpl_6e083<internal_Union_e13b5<T, Weak<U>>> {
    #[inline]
    pub unsafe fn internal_AllowFrom_Tagged_ClearedWeakValue_622_86945(value: Tagged_ClearedWeakValue) -> bool {
        internal_Is_Tagged_ClearedWeakValue_202_846eb::<T>(value)
            || internal_Is_T_202_67b8d::<Tagged_ClearedWeakValue, U, true>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_FixedArray_Weak_ByteArray> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e82cb<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_d0317::<T, U, V>(value) || internal_Is_T_202_e1305::<T, U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_f3d29<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_4e903::<T>(value) || internal_Is_T_202_640dd::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_FixedArray_Weak_FixedArray> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_fef19<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_d0317::<T, U, V>(value) || internal_Is_T_202_a5e4d::<T, U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_5e617<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_4e903::<T>(value) || internal_Is_T_202_dace3::<T>(value)
    }
}

impl CastTraitsImpl_JSPrototype {
    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_d9bf4(value: Tagged_Object) -> bool {
        Is_JSReceiver_Object(value) || Is_Null_Object(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_ReadOnly_FixedArray_ByteArray> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_54b93<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_ca9a5::<U>(value) || internal_Is_T_202_f305f::<U>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_01c99<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_e948b::<T>(value) || internal_Is_T_202_14885::<T>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_c4c9b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_3d5b5::<T>(value) || internal_Is_T_202_e23b9::<T>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_5ea99<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_d4289::<T, U, V>(value) || internal_Is_T_202_98d49::<T, U, V>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_343f9<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_35a7b::<T>(value) || internal_Is_T_202_166af::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_2cbb> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_9db53<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_ca9a5::<U>(value)
            || internal_Is_T_202_67b8d::<internal_Tagged_c3d49<U, Tagged_HeapObject>, ByteArray, false>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_6407f<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_e948b::<T>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
                ByteArray,
                false,
            >(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e80f9<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_3d5b5::<T>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
                ByteArray,
                false,
            >(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_5e5a9<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_d4289::<T, U, V>(value) || internal_Is_T_202_e1305::<T, U>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_b06cb<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_35a7b::<T>(value) || internal_Is_T_202_640dd::<T>(value)
    }
}

impl CastTraitsImpl_Union_Smi_FixedArray {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_849a9<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value) || internal_Is_T_202_fc17d::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_99a41<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value) || internal_Is_T_202_04cbd::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_ef905<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value) || internal_Is_T_202_7a517::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_a5195<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value) || internal_Is_T_202_d0317::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_18921<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value) || internal_Is_T_202_4e903::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<JSAny> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_59ecb<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value)
            || (internal_Is_T_202_7a345::<U>(value)
                || (internal_Is_T_202_522f5::<U>(value)
                    || (internal_Is_T_202_8a1df::<U>(value)
                        || (internal_Is_T_202_c8723::<U>(value)
                            || (internal_Is_T_202_50f09::<U>(value)
                                || (internal_Is_T_202_b00c5::<U>(value)
                                    || (internal_Is_T_202_ecb0b::<U>(value)
                                        || internal_Is_T_202_255f7::<U>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_02c79<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value)
            || (internal_Is_T_202_23d8b::<T>(value)
                || (internal_Is_T_202_fbcb1::<T>(value)
                    || (internal_Is_T_202_1a6cb::<T>(value)
                        || (internal_Is_T_202_765f9::<T>(value)
                            || (internal_Is_T_202_d57ad::<T>(value)
                                || (internal_Is_T_202_2be79::<T>(value)
                                    || (internal_Is_T_202_b969f::<T>(value)
                                        || internal_Is_T_202_367db::<T>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e607b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value)
            || (internal_Is_T_202_2535b::<T>(value)
                || (internal_Is_T_202_8a7ad::<T>(value)
                    || (internal_Is_T_202_4118d::<T>(value)
                        || (internal_Is_T_202_fd055::<T>(value)
                            || (internal_Is_T_202_cb2a3::<T>(value)
                                || (internal_Is_T_202_b8025::<T>(value)
                                    || (internal_Is_T_202_964ed::<T>(value)
                                        || internal_Is_T_202_c682b::<T, ByteArray>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_840c1<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value)
            || (internal_Is_T_202_91bfb::<T, U, V>(value)
                || (internal_Is_T_202_1332f::<T, U, V>(value)
                    || (internal_Is_T_202_a8dfb::<T, U, V>(value)
                        || (internal_Is_T_202_e8f0d::<T, U, V>(value)
                            || (internal_Is_T_202_4121f::<T, U, V>(value)
                                || (internal_Is_T_202_3efc9::<T, U, V>(value)
                                    || (internal_Is_T_202_d00d5::<T, U, V>(value)
                                        || internal_Is_T_202_34f49::<T, U, V>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e4b5f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value)
            || (internal_Is_T_202_20b67::<T>(value)
                || (internal_Is_T_202_d5317::<T>(value)
                    || (internal_Is_T_202_bdd53::<T>(value)
                        || (internal_Is_T_202_e222f::<T>(value)
                            || (internal_Is_T_202_59043::<T>(value)
                                || (internal_Is_T_202_57d4d::<T>(value)
                                    || (internal_Is_T_202_1186f::<T>(value)
                                        || internal_Is_T_202_5731d::<T>(value))))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_Object_Tagged_Object_622_2f096(value: Tagged_Object) -> bool {
        Is_Smi_Object(value)
            || (Is_HeapNumber_Object(value)
                || (Is_BigInt_Object(value)
                    || (Is_String__Object(value)
                        || (Is_Symbol_Object(value)
                            || (Is_Boolean_Object(value)
                                || (Is_Null_Object(value)
                                    || (Is_Undefined_Object(value) || Is_JSReceiver_Object(value))))))))
    }
}

impl internal_CastTraitsImpl_6e083<JSPrimitive> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_6bd33<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value)
            || (internal_Is_T_202_7a345::<U>(value)
                || (internal_Is_T_202_522f5::<U>(value)
                    || (internal_Is_T_202_8a1df::<U>(value)
                        || (internal_Is_T_202_c8723::<U>(value)
                            || (internal_Is_T_202_50f09::<U>(value)
                                || (internal_Is_T_202_b00c5::<U>(value) || internal_Is_T_202_ecb0b::<U>(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_382e7<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value)
            || (internal_Is_T_202_23d8b::<T>(value)
                || (internal_Is_T_202_fbcb1::<T>(value)
                    || (internal_Is_T_202_1a6cb::<T>(value)
                        || (internal_Is_T_202_765f9::<T>(value)
                            || (internal_Is_T_202_d57ad::<T>(value)
                                || (internal_Is_T_202_2be79::<T>(value) || internal_Is_T_202_b969f::<T>(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_9e6b3<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value)
            || (internal_Is_T_202_2535b::<T>(value)
                || (internal_Is_T_202_8a7ad::<T>(value)
                    || (internal_Is_T_202_4118d::<T>(value)
                        || (internal_Is_T_202_fd055::<T>(value)
                            || (internal_Is_T_202_cb2a3::<T>(value)
                                || (internal_Is_T_202_b8025::<T>(value) || internal_Is_T_202_964ed::<T>(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_f1c5d<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value)
            || (internal_Is_T_202_91bfb::<T, U, V>(value)
                || (internal_Is_T_202_1332f::<T, U, V>(value)
                    || (internal_Is_T_202_a8dfb::<T, U, V>(value)
                        || (internal_Is_T_202_e8f0d::<T, U, V>(value)
                            || (internal_Is_T_202_4121f::<T, U, V>(value)
                                || (internal_Is_T_202_3efc9::<T, U, V>(value)
                                    || internal_Is_T_202_d00d5::<T, U, V>(value)))))))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_008f5<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value)
            || (internal_Is_T_202_20b67::<T>(value)
                || (internal_Is_T_202_d5317::<T>(value)
                    || (internal_Is_T_202_bdd53::<T>(value)
                        || (internal_Is_T_202_e222f::<T>(value)
                            || (internal_Is_T_202_59043::<T>(value)
                                || (internal_Is_T_202_57d4d::<T>(value) || internal_Is_T_202_1186f::<T>(value)))))))
    }
}

impl CastTraitsImpl_Number {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e5907<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value) || internal_Is_T_202_7a345::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_eba33<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value) || internal_Is_T_202_23d8b::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_2df1b<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value) || internal_Is_T_202_2535b::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_b8a7f<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value) || internal_Is_T_202_91bfb::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_11c03<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value) || internal_Is_T_202_20b67::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<MaybeObject> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_a3685<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value)
            || (internal_Is_T_202_905e7::<U>(value)
                || internal_Is_T_202_67b8d::<internal_Tagged_c3d49<U, Tagged_HeapObject>, HeapObject, false>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_21c2d<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value)
            || (internal_Is_T_202_54201::<T>(value)
                || internal_Is_T_202_67b8d::<
                    internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
                    HeapObject,
                    false,
                >(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_66281<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value)
            || (internal_Is_T_202_8f3e1::<internal_Union_e13b5<T, ByteArray>>(value)
                || internal_Is_T_202_67b8d::<
                    internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
                    HeapObject,
                    false,
                >(value))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_343e7<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value)
            || (internal_Is_T_202_51d3d::<T, U, V>(value) || internal_Is_T_202_30bb3::<T, U>(value))
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_18f75<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value)
            || (internal_Is_T_202_e9cd9::<T>(value) || internal_Is_T_202_4797d::<T>(value))
    }
}

impl internal_CastTraitsImpl_6e083<Union_Smi_ReadOnly_FixedArray> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_0aacf<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value) || internal_Is_T_202_ca9a5::<U>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_6ce55<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value) || internal_Is_T_202_e948b::<T>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_df7e9<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value) || internal_Is_T_202_3d5b5::<T>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_068d3<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value) || internal_Is_T_202_d4289::<T, U, V>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_61bc3<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value) || internal_Is_T_202_35a7b::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Smi_Weak_FixedArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_59cb3<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_955e1::<U>(value)
            || internal_Is_T_202_67b8d::<internal_Tagged_c3d49<U, Tagged_HeapObject>, FixedArray, false>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_5ddfd<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_b1bb1::<T>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
                FixedArray,
                false,
            >(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_ac151<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_055fd::<T>(value)
            || internal_Is_T_202_67b8d::<
                internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
                FixedArray,
                false,
            >(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_f3e4b<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<internal_Union_e13b5<T, U>>(value) || internal_Is_T_202_a5e4d::<T, U>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_a1263<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_22d3d::<U>(value) || internal_Is_T_202_5c1a5::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_17495<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_de557::<T>(value) || internal_Is_T_202_dace3::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Weak_FixedArray_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_1b4b7<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        internal_Is_T_202_67b8d::<internal_Tagged_c3d49<U, Tagged_HeapObject>, FixedArray, false>(value)
            || internal_Is_T_202_f305f::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_e9683<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        internal_Is_T_202_67b8d::<
            internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
            FixedArray,
            false,
        >(value)
            || internal_Is_T_202_14885::<T>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_c0fdf<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        internal_Is_T_202_67b8d::<
            internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
            FixedArray,
            false,
        >(value)
            || internal_Is_T_202_e23b9::<T>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_80b67<T: Copy, U: Copy, V: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_a5e4d::<T, U>(value) || internal_Is_T_202_98d49::<T, U, V>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_6a18f<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_dace3::<T>(value) || internal_Is_T_202_166af::<T>(value)
    }
}

impl internal_CastTraitsImpl_6e083<Union_Weak_FixedArray_Weak_ByteArray> {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_3cd15<T: Copy, const N: bool>(value: T) -> bool {
        internal_Is_T_202_67b8d::<T, FixedArray, N>(value) || internal_Is_T_202_67b8d::<T, ByteArray, N>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_297a1<T: Copy, U: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, U>, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_a5e4d::<T, U>(value) || internal_Is_T_202_e1305::<T, U>(value)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_8d239<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        internal_Is_T_202_5c1a5::<U>(value) || internal_Is_T_202_3d653::<U>(value)
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_622_c70ed<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        internal_Is_T_202_dace3::<T>(value) || internal_Is_T_202_640dd::<T>(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsImpl_ClearedWeakValue {
    pub _empty: u8,
}

impl CastTraitsImpl_ClearedWeakValue {
    #[inline]
    pub unsafe fn internal_AllowFrom_T_630_ed63d<U: Copy>(value: internal_Tagged_c3d49<U, Tagged_HeapObject>) -> bool {
        value.base.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_630_42bfb<T: Copy>(
        value: internal_Tagged_c7fbf<ReadOnly<T>, internal_Tagged_c3d49<T, Tagged_HeapObject>>,
    ) -> bool {
        value.base.base.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_630_9863d<T: Copy>(
        value: internal_Tagged_351e1<internal_Union_e13b5<T, ByteArray>, Tagged_HeapObject>,
    ) -> bool {
        value.base.base.IsCleared::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_630_a7e85<U: Copy>(
        value: internal_Tagged_351e1<U, TaggedImpl<0, usize>>,
    ) -> bool {
        value.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
    }

    #[inline]
    pub unsafe fn internal_AllowFrom_T_630_68eaf<T: Copy>(value: internal_Tagged_91371<Weak<T>>) -> bool {
        value.base.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
    }
}

/// ReadOnly<T> is a strong predicate on T, so it is a plain CastTraits
/// specialization and goes through the primary CastTraitsImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits<To> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<To>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Object {
    pub _empty: u8,
}

impl CastTraits_Object {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Smi {
    pub _empty: u8,
}

impl CastTraits_Smi {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { value.base.internal_IsSmi_const_be119() }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_HeapObject {
    pub _empty: u8,
}

impl CastTraits_HeapObject {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool {
        value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { true }
}
