// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compilation-cache-table-inl.h, src/objects/compilation-cache-table.cc, src/objects/compilation-cache-table.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_Tagged_Script_f480};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{AllocationHint, LanguageMode, LanguageModeSize, allocation_type, is_strict};
use crate::src::copies::base::hashing::{hash_combine_u32, hash_combine_usize_u32_i32_i32_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Object, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, HashTableBase, HashTableKey, HashTableKey_vtable};
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray, IsRegExpDataWrapper, IsSharedFunctionInfo, IsString, IsWeakFixedArray,
    IsWeakFixedArray_Tagged_HeapObject,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak, MakeWeak_HeapObject, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_Union_TheHole_WeakFixedArray, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, internal_Union_e13b5};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::IsolateForSandbox;

impl CompilationCacheTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn PrimaryValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(entry)
            .wrapping_add(1) as u32,
        )
    }

    #[inline]
    pub unsafe fn SetPrimaryValueAt(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(entry)
            .wrapping_add(1) as u32,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn EvalJSFunctionsValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Union_TheHole_WeakFixedArray {
        const { assert!(CompilationCacheShape::kEntrySize == 3) };
        internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<internal_Union_e13b5<TheHole, WeakFixedArray>>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base.base.base,
                HashTable::<Self, CompilationCacheShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                    { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                    { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
                >(entry)
                .wrapping_add(2) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetEvalJSFunctionsValueAt(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Union_TheHole_WeakFixedArray,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(entry)
            .wrapping_add(2) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }
}

/// The key in a script cache is a WeakFixedArray containing a weak pointer to
/// the Script. The corresponding value can be either the root SharedFunctionInfo
/// or undefined. The purpose of storing the root SharedFunctionInfo as the value
/// is to keep it alive, not to save a lookup on the Script. A newly added entry
/// always contains the root SharedFunctionInfo. After the root
/// SharedFunctionInfo has aged sufficiently, it is replaced with undefined. In
/// this way, all strong references to large objects are dropped, but there is
/// still a way to get the Script if it happens to still be alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCacheKey_vtable {
    pub IsMatch: unsafe fn(*mut ScriptCacheKey, usize) -> bool,
    pub destroy: unsafe fn(*mut ScriptCacheKey),
    pub delete: unsafe fn(*mut ScriptCacheKey),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCacheKey {
    pub base: HashTableKey,
    pub source_: Handle<String_>,
    pub name_: MaybeHandle<Object>,
    pub line_offset_: i32,
    pub column_offset_: i32,
    pub origin_options_: ScriptOriginOptions,
    pub host_defined_options_: MaybeHandle<Object>,
    pub wrapped_arguments_: MaybeHandle<FixedArray>,
    pub isolate_: *mut Isolate,
}

pub static ScriptCacheKey_VTABLE: rt::Const<(rt::VTable<ScriptCacheKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCacheKey_vtable {
        IsMatch: |p0, p1| unsafe { ScriptCacheKey::IsMatch(p0, rt::same_bytes(p1)) },
        destroy: ScriptCacheKey::dtor,
        delete: |p0| unsafe {
            ScriptCacheKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ScriptCacheKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashTableKey::dtor(this as *mut HashTableKey); }
}

pub type ScriptCacheKey_Index = u32;
impl ScriptCacheKey {
    pub const kHash: ScriptCacheKey_Index = 0;
    pub const kWeakScript: ScriptCacheKey_Index = 1;
    pub const kEnd: ScriptCacheKey_Index = 2;
}

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn RegExpHash(string: internal_Tagged_c3d49<String_>, flags: Tagged_Smi) -> u32 {
        Name::EnsureHash(string.op_arrow() as *mut Name).wrapping_add(flags.value() as u32)
    }

    #[inline]
    pub unsafe fn EvalHash(
        source: internal_Tagged_c3d49<String_>,
        shared: internal_Tagged_c3d49<SharedFunctionInfo>,
        language_mode: LanguageMode,
        position: i32,
    ) -> u32 {
        let mut hash = Name::EnsureHash(source.op_arrow() as *mut Name);
        if SharedFunctionInfo::HasSourceCode(shared.op_arrow()) {
            // Instead of using the SharedFunctionInfo pointer in the hash
            // code computation, we use a combination of the hash of the
            // script source code and the start position of the calling scope.
            // We do this to ensure that the cache entries can survive garbage
            // collection.
            let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            hash ^= Name::EnsureHash(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Script::source(script.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *mut Name,
            );
        }
        const { assert!(LanguageModeSize == 2) };
        if is_strict(language_mode) {
            hash ^= 0x8000;
        }
        hash = hash.wrapping_add(position as u32);
        hash
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, object: Tagged_Object) -> u32 {
        // Eval: The key field contains the hash as a Number.
        if IsNumber(object) {
            return rt::f64_to_u32(Object::NumberValue_Tagged_Object(object));
        }
        // Code: The key field contains the SFI key.
        if IsSharedFunctionInfo(object) {
            return SharedFunctionInfo::Hash(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        // Script.
        if IsWeakFixedArray(object) {
            return Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                        object,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    ScriptCacheKey::kHash,
                )
                .base
                .ToSmi()
                .base,
            )) as u32;
        }
        // RegExpData: The key field (and the value field) contains the RegExpData
        // object.
        if IsRegExpDataWrapper(object) {
            let re_wrapper = internal_Cast_Tagged_Object_SourceLocation_520_19179::<RegExpDataWrapper>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            let isolate = Isolate::Current();
            let data = RegExpDataWrapper::data(re_wrapper.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
            return Self::RegExpHash(
                RegExpData::original_source(data.op_arrow()),
                Smi::FromInt(RegExpData::flags(data.op_arrow()).to_u32() as i32),
            );
        }
        // Eval: See EvalCacheKey::ToHandle for the encoding.
        let val = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            object,
            SourceLocation::CurrentIfDebug(),
        );
        let source = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                val.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let language_unchecked = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            val.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
        ));
        let language_mode: LanguageMode = language_unchecked != 0;
        let position = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            val.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3,
        ));
        let shared = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            val.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        );
        Self::EvalHash(
            source,
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                shared,
                SourceLocation::CurrentIfDebug(),
            ),
            language_mode,
            position,
        )
    }
}

impl InfoCellPair {
    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        shared: internal_Tagged_c3d49<SharedFunctionInfo>,
        js_function: internal_Tagged_c3d49<JSFunction>,
    ) -> Self {
        Self {
            is_compiled_scope_: if !shared.base.is_null() {
                SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow(), isolate)
            } else {
                IsCompiledScope::new()
            },
            shared_: shared,
            js_function_: js_function,
        }
    }
}

pub unsafe fn SearchLiteralsMap(
    cache: internal_Tagged_c3d49<CompilationCacheTable>,
    cache_entry: InternalIndex,
    native_context: internal_Tagged_c3d49<Context>,
) -> internal_Tagged_c3d49<JSFunction> {
    let obj = CompilationCacheTable::EvalJSFunctionsValueAt(cache.op_arrow(), cache_entry);
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    if IsWeakFixedArray_Tagged_HeapObject(obj.base) {
        let literals_map = internal_Cast_T_SourceLocation_520_31341::<
            internal_Union_e13b5<TheHole, WeakFixedArray>,
            WeakFixedArray,
        >(obj, SourceLocation::CurrentIfDebug());
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            literals_map.op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            let mut js_function = <internal_Tagged_c3d49<JSFunction>>::new();
            if {
                let mut t_2 = rt::room!(__Cr_optional_15d95<internal_Tagged_c3d49<NativeContext>>);
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    literals_map.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i,
                )
                .base
                .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut js_function as *mut Tagged_HeapObject,
                ) && {
                    t_2 = JSReceiver::GetCreationContext(js_function.op_arrow() as *const JSReceiver);
                    (*__Cr_optional_15d95::<internal_Tagged_c3d49<NativeContext>>::__Cr_value_35947(&raw mut t_2))
                        .base
                        .base
                        .op_eq::<1>(native_context.base.base)
                }
            } {
                return js_function;
            }
        }
    }
    <internal_Tagged_c3d49<JSFunction>>::new()
}

pub unsafe fn AddToJSFunctionMap(
    cache: DirectHandle<CompilationCacheTable>,
    cache_entry: InternalIndex,
    js_function: DirectHandle<JSFunction>,
) {
    let isolate = Isolate::Current();
    let mut new_js_functions = DirectHandle::<WeakFixedArray>::new();
    let mut entry = __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
    let obj = Tagged_Object::new_TaggedImpl_1_usize(
        CompilationCacheTable::EvalJSFunctionsValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            cache_entry,
        )
        .base
        .base,
    );
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    if IsTheHole(obj)
        || *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const FixedArrayBase,
        )) == 0
    {
        new_js_functions = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1,
                allocation_type::kOld,
            ),
        );
        __Cr_optional_15d95::<u32>::__Cr_op_assign_i32_0_i32_ref_444_fd6fc(&raw mut entry, 0);
    } else {
        let old_js_functions = DirectHandle::<WeakFixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Can we reuse an entry?
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            old_js_functions.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < length {
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                old_js_functions.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            )
            .base
            .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            {
                new_js_functions = old_js_functions;
                entry = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !entry.__Cr_to_bool_const_b2e93() {
            // Copy old optimized code map and append one new entry.
            new_js_functions = Factory::CopyWeakFixedArrayAndGrow(Isolate::factory(isolate), old_js_functions, 1);
            entry = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    old_js_functions.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                )),
            );
        }
    }
    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
        new_js_functions.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut entry),
        Tagged_MaybeObject::internal_new_T_674_249b7::<JSFunction>(MakeWeak::<JSFunction>(
            js_function.internal_op_deref_const_6bcd5(),
        )),
        kDefaultMode,
    );
    let old_js_functions = Tagged_Object::new_TaggedImpl_1_usize(
        CompilationCacheTable::EvalJSFunctionsValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            cache_entry,
        )
        .base
        .base,
    );
    if old_js_functions.base.op_ne::<1>(new_js_functions.internal_op_deref_const_6bcd5().base.base) {
        CompilationCacheTable::SetEvalJSFunctionsValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            cache_entry,
            Tagged_Union_TheHole_WeakFixedArray::internal_new_T_674_418ab::<WeakFixedArray>(
                new_js_functions.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
}

/// EvalCacheKeys are used as keys in the eval cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalCacheKey_vtable {
    pub IsMatch: unsafe fn(*mut EvalCacheKey, usize) -> bool,
    pub destroy: unsafe fn(*mut EvalCacheKey),
    pub delete: unsafe fn(*mut EvalCacheKey),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalCacheKey {
    pub base: HashTableKey,
    pub source_: DirectHandle<String_>,
    pub shared_: DirectHandle<SharedFunctionInfo>,
    pub language_mode_: LanguageMode,
    pub position_: i32,
}

pub static EvalCacheKey_VTABLE: rt::Const<(rt::VTable<EvalCacheKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvalCacheKey_vtable {
        IsMatch: |p0, p1| unsafe { EvalCacheKey::IsMatch(p0, rt::same_bytes(p1)) },
        destroy: EvalCacheKey::dtor,
        delete: |p0| unsafe {
            EvalCacheKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl EvalCacheKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashTableKey::dtor(this as *mut HashTableKey); }

    /// This tuple unambiguously identifies calls to eval() or
    /// CreateDynamicFunction() (such as through the Function() constructor).
    /// * source is the string passed into eval(). For dynamic functions, this is
    ///   the effective source for the function, some of which is implicitly
    ///   generated.
    /// * shared is the shared function info for the function containing the call
    ///   to eval(). for dynamic functions, shared is the native context closure.
    /// * When positive, position is the position in the source where eval is
    ///   called. When negative, position is the negation of the position in the
    ///   dynamic function's effective source where the ')' ends the parameters.
    #[inline]
    pub unsafe fn new(
        source: DirectHandle<String_>,
        shared: DirectHandle<SharedFunctionInfo>,
        language_mode: LanguageMode,
        position: i32,
    ) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::EvalHash(
                source.internal_op_deref_const_6bcd5(),
                shared.internal_op_deref_const_6bcd5(),
                language_mode,
                position,
            )),
            source_: source,
            shared_: shared,
            language_mode_: language_mode,
            position_: position,
        };
        this.base.vptr = &raw const EvalCacheKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn IsMatch(this: *mut Self, other: Tagged_Object) -> bool {
        let other_array =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(other, SourceLocation::CurrentIfDebug());
        if (*this).shared_.internal_op_deref_const_6bcd5().base.base.op_ne::<1>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                other_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            )
            .base,
        ) {
            return false;
        }
        let language_unchecked = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            other_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
        ));
        let language_mode: LanguageMode = language_unchecked != 0;
        if language_mode != (*this).language_mode_ {
            return false;
        }
        let position = Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            other_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3,
        ));
        if position != (*this).position_ {
            return false;
        }
        let source = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                other_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        String_::Equals(source.op_arrow(), (*this).source_.internal_op_deref_const_6bcd5())
    }

    #[inline]
    pub unsafe fn AsHandle(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<Object> {
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                4,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            Tagged_Object::new_TaggedImpl_1_usize((*this).shared_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            1,
            Tagged_Object::new_TaggedImpl_1_usize((*this).source_.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            2,
            Smi::FromEnum_LanguageMode((*this).language_mode_),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            3,
            Smi::FromInt((*this).position_),
        );
        HeapObject::set_map(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map(),
            ),
        );
        DirectHandle::<Object>::new_T_669::<FixedArray>(array)
    }
}

/// RegExpKey carries the source and flags of a regular expression as key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpKey_vtable {
    pub IsMatch: unsafe fn(*mut RegExpKey, usize) -> bool,
    pub destroy: unsafe fn(*mut RegExpKey),
    pub delete: unsafe fn(*mut RegExpKey),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpKey {
    pub base: HashTableKey,
    pub isolate_: *mut Isolate,
    pub string_: DirectHandle<String_>,
    pub flags_: Flags<u32>,
}

pub static RegExpKey_VTABLE: rt::Const<(rt::VTable<RegExpKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegExpKey_vtable {
        IsMatch: |p0, p1| unsafe { RegExpKey::IsMatch(p0, rt::same_bytes(p1)) },
        destroy: RegExpKey::dtor,
        delete: |p0| unsafe {
            RegExpKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl RegExpKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HashTableKey::dtor(this as *mut HashTableKey); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, string: DirectHandle<String_>, flags: Flags<u32>) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::RegExpHash(
                string.internal_op_deref_const_6bcd5(),
                Smi::FromInt(flags.to_u32() as i32),
            )),
            isolate_: isolate,
            string_: string,
            flags_: flags,
        };
        this.base.vptr = &raw const RegExpKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Rather than storing the key in the hash table, a pointer to the
    /// stored value is stored where the key should be.  IsMatch then
    /// compares the search key to the found object, rather than comparing
    /// a key to a key.
    /// TODO(pthier): Loading the data via TrustedPointerTable on every key check
    /// is not great.
    #[inline]
    pub unsafe fn IsMatch(this: *mut Self, obj: Tagged_Object) -> bool {
        let val = RegExpDataWrapper::data(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<RegExpDataWrapper>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
        String_::Equals(
            (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            RegExpData::original_source(val.op_arrow()),
        ) && (*this).flags_.base_op_eq_T_const_3938b(RegExpData::flags(val.op_arrow()))
    }
}

pub unsafe fn ScriptHash(
    source: internal_Tagged_c3d49<String_>,
    maybe_name: MaybeDirectHandle<Object>,
    line_offset: i32,
    column_offset: i32,
    origin_options: ScriptOriginOptions,
    isolate: *mut Isolate,
) -> Tagged_Smi {
    let mut hash = hash_combine_u32(Name::EnsureHash(source.op_arrow() as *mut Name));
    let mut name = DirectHandle::<Object>::new();
    if maybe_name.internal_ToHandle_T_const_282_87837(&raw mut name) && IsString(name.internal_op_deref_const_1a7e3()) {
        hash = hash_combine_usize_u32_i32_i32_i32(
            hash,
            &Name::EnsureHash(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    name.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *mut Name,
            ),
            &raw const line_offset,
            &raw const column_offset,
            &origin_options.Flags(),
        );
    }
    // The upper bits of the hash are discarded so that the value fits in a Smi.
    Smi::From31BitPattern((hash & !(1u32 << 31) as usize) as i32)
}

impl ScriptCacheKey {
    /// We only reuse a cached function for some script source code if the
    /// script originates from the same place. This is to avoid issues
    /// when reporting errors, etc.
    pub unsafe fn MatchesScript(this: *mut Self, script: internal_Tagged_c3d49<Script>) -> bool {
        // If the script name isn't set, the boilerplate script should have
        // an undefined name to have the same origin.
        let mut name = Handle::<Object>::new();
        if !(*this).name_.internal_ToHandle_T_const_64_1503d(&raw mut name) {
            return IsUndefined(Script::name(script.op_arrow()));
        }
        // Do the fast bailout checks first.
        if (*this).line_offset_ != Script::line_offset(script.op_arrow()) {
            return false;
        }
        if (*this).column_offset_ != Script::column_offset(script.op_arrow()) {
            return false;
        }
        // Check that both names are strings. If not, no match.
        if !IsString(name.internal_op_deref_const_2e33d()) || !IsString(Script::name(script.op_arrow())) {
            return false;
        }
        // Are the origin_options same?
        if (*this).origin_options_.Flags() != Script::origin_options(script.op_arrow()).Flags() {
            return false;
        }
        // Compare the two name strings for equality.
        if !String_::Equals(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                name.internal_op_deref_const_2e33d(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Script::name(script.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
        ) {
            return false;
        }
        let mut wrapped_arguments_handle = Handle::<FixedArray>::new();
        if (*this).wrapped_arguments_.internal_ToHandle_T_const_64_1503d(&raw mut wrapped_arguments_handle) {
            if !Script::is_wrapped(script.op_arrow()) {
                return false;
            }
            let wrapped_arguments = wrapped_arguments_handle.internal_op_deref_const_a21ff();
            let other_wrapped_arguments = Script::wrapped_arguments(script.op_arrow());
            let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                wrapped_arguments.op_arrow() as *const FixedArrayBase,
            ));
            if length
                != *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    other_wrapped_arguments.op_arrow() as *const FixedArrayBase,
                ))
            {
                return false;
            }
            for i in 0..length {
                let arg = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    wrapped_arguments.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                let other_arg = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    other_wrapped_arguments.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                if !String_::Equals(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        arg,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        other_arg,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ) {
                    return false;
                }
            }
        } else if Script::is_wrapped(script.op_arrow()) {
            return false;
        }
        // Don't compare host options if the script was deserialized because we didn't
        // serialize host options (see CodeSerializer::SerializeObjectImpl())
        if Script::deserialized(script.op_arrow())
            && Script::host_defined_options(script.op_arrow())
                .base
                .base
                .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array().base.base.base)
        {
            return true;
        }
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context
        let mut maybe_host_defined_options = Handle::<Object>::new();
        if !(*this).host_defined_options_.internal_ToHandle_T_const_64_1503d(&raw mut maybe_host_defined_options) {
            maybe_host_defined_options =
                Handle::<Object>::new_T_172::<FixedArray>(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                ));
        }
        let host_defined_options = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            maybe_host_defined_options.internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        );
        let script_options = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, FixedArray>(
            Script::host_defined_options(script.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            host_defined_options.op_arrow() as *const FixedArrayBase,
        ));
        if length
            != *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                script_options.op_arrow() as *const FixedArrayBase,
            ))
        {
            return false;
        }
        for i in 0..length {
            // host-defined options is a v8::PrimitiveArray.
            if !Object::StrictEquals(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    host_defined_options.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    script_options.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
            ) {
                return false;
            }
        }
        true
    }

    pub unsafe fn ctor(
        this: *mut Self,
        source: Handle<String_>,
        script_details: *const ScriptDetails,
        isolate: *mut Isolate,
    ) {
        Self::ctor_MaybeHandle_Object(
            this,
            source,
            (*script_details).name_obj,
            (*script_details).line_offset,
            (*script_details).column_offset,
            (*script_details).origin_options,
            (*script_details).host_defined_options,
            (*script_details).wrapped_arguments,
            isolate,
        );
    }

    pub unsafe fn ctor_MaybeHandle_Object(
        this: *mut Self,
        source: Handle<String_>,
        name: MaybeHandle<Object>,
        line_offset: i32,
        column_offset: i32,
        origin_options: ScriptOriginOptions,
        host_defined_options: MaybeHandle<Object>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        isolate: *mut Isolate,
    ) {
        *(this as *mut HashTableKey) = HashTableKey::new(
            ScriptHash(
                source.internal_op_deref_const_a21ff(),
                MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(name),
                line_offset,
                column_offset,
                origin_options,
                isolate,
            )
            .value() as u32,
        );
        (*this).base.vptr = &raw const ScriptCacheKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_ = source;
        (*this).name_ = name;
        (*this).line_offset_ = line_offset;
        (*this).column_offset_ = column_offset;
        (*this).origin_options_ = origin_options;
        (*this).host_defined_options_ = host_defined_options;
        (*this).wrapped_arguments_ = maybe_wrapped_arguments;
        (*this).isolate_ = isolate;
    }

    pub unsafe fn IsMatch(this: *mut Self, other: Tagged_Object) -> bool {
        let other_array = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
            other,
            SourceLocation::CurrentIfDebug(),
        );
        // A hash check can quickly reject many non-matches, even though this step
        // isn't strictly necessary.
        let other_hash = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
            other_array.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kHash,
        )
        .base
        .ToSmi()
        .value() as u32;
        if other_hash != HashTableKey::Hash(this as *const HashTableKey) {
            return false;
        }
        let mut other_script_object = Tagged_HeapObject::new();
        if !<TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
            other_array.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kWeakScript,
        )
        .base
        .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut other_script_object)
        {
            return false;
        }
        let other_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            other_script_object,
            SourceLocation::CurrentIfDebug(),
        );
        let other_source = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Script::source(other_script.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        String_::Equals(other_source.op_arrow(), (*this).source_.internal_op_deref_const_a21ff())
            && Self::MatchesScript(this, other_script)
    }

    pub unsafe fn AsHandle(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object> {
        let array = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::kEnd,
                allocation_type::kYoung,
            ),
        );
        // Any SharedFunctionInfo being stored in the script cache should have a
        // Script.
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_MaybeObject_enable_if_0(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kHash,
            Smi::FromInt(HashTableKey::Hash(this as *const HashTableKey) as i32),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kWeakScript,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(SharedFunctionInfo::script(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))),
            kDefaultMode,
        );
        DirectHandle::<Object>::new_T_669::<WeakFixedArray>(array)
    }
}

impl CompilationCacheScriptLookupResult {
    pub unsafe fn GetRawObjects(this: *const Self) -> pair_Tagged_Script_f480 {
        let mut result = pair_Tagged_Script_f480::new_9a9f();
        let mut script = Handle::<Script>::new();
        if (*this).script_.internal_ToHandle_T_const_64_1503d(&raw mut script) {
            result.first = script.internal_op_deref_const_a21ff();
        }
        let mut toplevel_sfi = Handle::<SharedFunctionInfo>::new();
        if (*this).toplevel_sfi_.internal_ToHandle_T_const_64_1503d(&raw mut toplevel_sfi) {
            result.second = toplevel_sfi.internal_op_deref_const_a21ff();
        }
        result
    }

    pub unsafe fn FromRawObjects(raw: pair_Tagged_Script_f480, isolate: *mut Isolate) -> Self {
        let mut result = Self::new();
        if !raw.first.base.is_null() {
            result.script_ = MaybeHandle::<Script>::new_T_39::<Script>(
                internal_handle_T_Isolate_ptr_72_3c72b::<Script>(raw.first, isolate),
            );
        }
        if !raw.second.base.is_null() {
            result.is_compiled_scope_ = SharedFunctionInfo::is_compiled_scope_Isolate(raw.second.op_arrow(), isolate);
            if result.is_compiled_scope_.is_compiled() {
                result.toplevel_sfi_ = MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(
                    internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(raw.second, isolate),
                );
            }
        }
        result
    }
}

impl CompilationCacheTable {
    /// The 'script' cache contains SharedFunctionInfos. Once a root
    /// SharedFunctionInfo has become old enough that its bytecode is flushed, the
    /// entry is still present and can be used to get the Script.
    pub unsafe fn LookupScript(
        table: DirectHandle<Self>,
        mut src: Handle<String_>,
        script_details: *const ScriptDetails,
        isolate: *mut Isolate,
    ) -> CompilationCacheScriptLookupResult {
        src = String_::Flatten_String__Handle(isolate, src, allocation_type::kYoung);
        rt::local!(key, ScriptCacheKey);
        ScriptCacheKey::ctor(key, src, script_details, isolate);
        let entry = HashTable::<Self, CompilationCacheShape>::FindEntry_Isolate_HashTableKey_ptr(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return CompilationCacheScriptLookupResult::new();
        }
        let key_in_table = HashTable::<Self, CompilationCacheShape>::internal_KeyAt_InternalIndex_11b59::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
        );
        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                    key_in_table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                ScriptCacheKey::kWeakScript,
            )
            .base
            .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            SourceLocation::CurrentIfDebug(),
        );
        let obj = Self::PrimaryValueAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
        let mut toplevel_sfi = <internal_Tagged_c3d49<SharedFunctionInfo>>::new();
        if !IsUndefined(obj) {
            toplevel_sfi = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
        }
        CompilationCacheScriptLookupResult::FromRawObjects(
            __Cr_make_pair_T_T_525_9be21::<internal_Tagged_c3d49<Script>, internal_Tagged_c3d49<SharedFunctionInfo>>(
                script,
                toplevel_sfi,
            ),
            isolate,
        )
    }

    /// Eval code only gets cached after a second probe for the
    /// code object. To do so, on first "put" only a hash identifying the
    /// source is entered into the cache, mapping it to a lifetime count of
    /// the hash. On each call to Age all such lifetimes get reduced, and
    /// removed once they reach zero. If a second put is called while such
    /// a hash is live in the cache, the hash gets replaced by an actual
    /// cache entry. Age also removes stale live entries from the cache.
    /// Such entries are identified by SharedFunctionInfos pointing to
    /// either the recompilation stub, or to "old" code. This avoids memory
    /// leaks due to premature caching of eval strings that are
    /// never needed later.
    pub unsafe fn LookupEval(
        table: DirectHandle<Self>,
        mut src: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        native_context: DirectHandle<NativeContext>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let empty_result = InfoCellPair::new();
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable::<Self, CompilationCacheShape>::FindEntry_Isolate_HashTableKey_ptr(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return empty_result;
        }
        if !IsFixedArray(HashTable::<Self, CompilationCacheShape>::internal_KeyAt_InternalIndex_11b59::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
        )) {
            return empty_result;
        }
        let obj = Self::PrimaryValueAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
        if !IsSharedFunctionInfo(obj) {
            return empty_result;
        }
        const { assert!(CompilationCacheShape::kEntrySize == 3) };
        let js_function = SearchLiteralsMap(
            table.internal_op_deref_const_6bcd5(),
            entry,
            <internal_Tagged_c3d49<Context>>::internal_new_T_768_2b277::<NativeContext>(
                native_context.internal_op_deref_const_6bcd5(),
            ),
        );
        InfoCellPair::new_Isolate_ptr(
            isolate,
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            ),
            js_function,
        )
    }

    /// The RegExp cache contains RegExpData objects.
    pub unsafe fn LookupRegExp(this: *mut Self, src: DirectHandle<String_>, flags: Flags<u32>) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        let mut key = RegExpKey::new(isolate, src, flags);
        let entry = HashTable::<Self, CompilationCacheShape>::FindEntry_Isolate_HashTableKey_ptr(
            this as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Self::PrimaryValueAt(this, entry), isolate)
    }

    pub unsafe fn EnsureScriptTableCapacity(isolate: *mut Isolate, cache: Handle<Self>) -> Handle<Self> {
        if HashTable::<Self, CompilationCacheShape>::HasSufficientCapacityToAdd(
            cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            1,
        ) {
            return cache;
        }
        // Before resizing, delete are any entries whose keys contain cleared weak
        // pointers.
        let mut range_1 =
            HashTableBase::IterateEntries(cache.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable::<Self, CompilationCacheShape>::internal_ToKey_InternalIndex_Tagged_Object_ptr_e859f::<
                    *mut HashTableKey,
                    { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                    { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
                >(
                    cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
                    entry,
                    &raw mut key,
                ) {
                    break 'next;
                }
                if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WeakFixedArray>(
                        key,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    ScriptCacheKey::kWeakScript,
                )
                .base
                .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                {
                    Self::RemoveEntry(cache.internal_op_arrow_const_e867b().op_arrow(), entry);
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        HashTable::<Self, CompilationCacheShape>::EnsureCapacity_Isolate_Handle_Handle_CompilationCacheTable(
            isolate,
            cache,
            1,
            allocation_type::kYoung,
        )
    }

    pub unsafe fn PutScript(
        mut cache: Handle<Self>,
        mut src: Handle<String_>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        value: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> DirectHandle<Self> {
        src = String_::Flatten_String__Handle(isolate, src, allocation_type::kYoung);
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(value.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut script_name = MaybeHandle::<Object>::new();
        if IsString(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
            script_name = MaybeHandle::<Object>::new_T_39::<Object>(handle_Object(
                Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ));
        }
        let host_defined_options = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
            Script::host_defined_options(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        rt::local!(key, ScriptCacheKey);
        ScriptCacheKey::ctor_MaybeHandle_Object(
            key,
            src,
            script_name,
            Script::line_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Script::column_offset(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            Script::origin_options(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            MaybeHandle::<Object>::new_T_39::<FixedArray>(host_defined_options),
            maybe_wrapped_arguments,
            isolate,
        );
        let k = ScriptCacheKey::AsHandle(key, isolate, value);
        // Check whether there is already a matching entry. If so, we must overwrite
        // it. This allows an entry whose value is undefined to upgrade to contain a
        // SharedFunctionInfo.
        let mut entry = HashTable::<Self, CompilationCacheShape>::FindEntry_Isolate_HashTableKey_ptr(
            cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            key as *mut HashTableKey,
        );
        let found_existing = entry.is_found();
        if !found_existing {
            cache = Self::EnsureScriptTableCapacity(isolate, cache);
            entry = HashTable::<Self, CompilationCacheShape>::internal_FindInsertionEntry_Isolate_ptr_u32_171_35ba7::<
                { CompilationCacheShape::kDoHashSpreading },
                { CompilationCacheShape::kHashBits },
                { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
                { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
            >(
                cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
                isolate,
                HashTableKey::Hash(key as *const HashTableKey),
            );
        }
        // We might be tempted to DCHECK here that the Script in the existing entry
        // matches the Script in the new key. However, replacing an existing Script
        // can still happen in some edge cases that aren't common enough to be worth
        // fixing. Consider the following unlikely sequence of events:
        // 1. BackgroundMergeTask::SetUpOnMainThread finds a script S1 in the cache.
        // 2. DevTools is attached and clears the cache.
        // 3. DevTools is detached; the cache is re-enabled.
        // 4. A new instance of the script, S2, is compiled and placed into the cache.
        // 5. The merge from step 1 finishes on the main thread, still using S1, and
        //    places S1 into the cache, replacing S2.
        HashTable::<Self, CompilationCacheShape>::internal_SetKeyAt_InternalIndex_Tagged_Object_WriteBarrierMode_1f6db::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            k.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(value.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        if !found_existing {
            HashTableBase::ElementAdded(cache.internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase);
        }
        DirectHandle::<Self>::internal_new_T_674_f08ef(cache)
    }

    /// Adds a new native-context-specific feedback back to an existing entry.
    /// Bails out if no existing entry was found.
    pub unsafe fn UpdateEval(
        table: DirectHandle<Self>,
        mut src: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable::<Self, CompilationCacheShape>::FindEntry_Isolate_HashTableKey_ptr(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return;
        }
        if !IsFixedArray(HashTable::<Self, CompilationCacheShape>::internal_KeyAt_InternalIndex_11b59::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
        )) {
            return;
        }
        let obj = Self::PrimaryValueAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
        if !IsSharedFunctionInfo(obj) {
            return;
        }
        AddToJSFunctionMap(table, entry, js_function);
    }

    pub unsafe fn PutEval(
        mut cache: DirectHandle<Self>,
        mut src: DirectHandle<String_>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) -> DirectHandle<Self> {
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(
            src,
            outer_info,
            SharedFunctionInfo::language_mode(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            position,
        );
        // Create a dummy entry to mark that this key has already been inserted once.
        cache = HashTable::<Self, CompilationCacheShape>::EnsureCapacity_Isolate_DirectHandle_DirectHandle_CompilationCacheTable(isolate, cache, 1, allocation_type::kYoung);
        let entry = HashTable::<Self, CompilationCacheShape>::internal_FindInsertionEntry_Isolate_ptr_u32_171_35ba7::<
            { CompilationCacheShape::kDoHashSpreading },
            { CompilationCacheShape::kHashBits },
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            HashTableKey::Hash(&raw const key.base),
        );
        let k = EvalCacheKey::AsHandle(&raw mut key, isolate);
        HashTable::<Self, CompilationCacheShape>::internal_SetKeyAt_InternalIndex_Tagged_Object_WriteBarrierMode_1f6db::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            k.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFunction::shared(js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetEvalJSFunctionsValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Union_TheHole_WeakFixedArray::internal_new_T_674_75701::<TheHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // AddToFeedbackCellsMap may allocate a new sub-array to live in the
        // entry, but it won't change the cache array. Therefore EntryToIndex
        // and entry remains correct.
        AddToJSFunctionMap(cache, entry, js_function);
        HashTableBase::ElementAdded(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase);
        cache
    }

    pub unsafe fn PutRegExp(
        isolate: *mut Isolate,
        mut cache: DirectHandle<Self>,
        src: DirectHandle<String_>,
        flags: Flags<u32>,
        value: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let key = RegExpKey::new(isolate, src, flags);
        cache = HashTable::<Self, CompilationCacheShape>::EnsureCapacity_Isolate_DirectHandle_DirectHandle_CompilationCacheTable(isolate, cache, 1, allocation_type::kYoung);
        let entry = HashTable::<Self, CompilationCacheShape>::internal_FindInsertionEntry_Isolate_ptr_u32_171_35ba7::<
            { CompilationCacheShape::kDoHashSpreading },
            { CompilationCacheShape::kHashBits },
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            HashTableKey::Hash(&raw const key.base),
        );
        // We store the value in the key slot, and compare the search key
        // to the stored value with a custom IsMatch function during lookups.
        HashTable::<Self, CompilationCacheShape>::internal_SetKeyAt_InternalIndex_Tagged_Object_WriteBarrierMode_1f6db::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(value.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(value.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        HashTableBase::ElementAdded(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTableBase);
        cache
    }

    pub unsafe fn Remove(this: *mut Self, value: Tagged_Object) {
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*this).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let entry = InternalIndex::op_deref(&raw mut begin_1);
            if Self::PrimaryValueAt(this, entry).base.op_eq::<1>(value.base) {
                Self::RemoveEntry(this, entry);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn RemoveEntry(this: *mut Self, entry: InternalIndex) {
        let entry_index = HashTable::<Self, CompilationCacheShape>::internal_EntryToIndex_InternalIndex_1ad61::<
            { HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b },
            { HashTable::<Self, CompilationCacheShape>::internal_kElementsStartIndex_ba28f },
        >(entry);
        let the_hole_value = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        for i in 0..HashTable::<Self, CompilationCacheShape>::internal_kEntrySize_faf8b {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                &raw mut (*this).base.base.base.base,
                entry_index.wrapping_add(i) as u32,
                the_hole_value,
                SKIP_WRITE_BARRIER,
            );
        }
        HashTableBase::ElementRemoved(&raw mut (*this).base.base);
        // This table does not shrink upon deletion. The script cache depends on that
        // fact, because EnsureScriptTableCapacity calls RemoveEntry at a time when
        // shrinking the table would be counterproductive.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheShape {
    pub _empty: u8,
}

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn IsMatch(key: *mut HashTableKey, value: Tagged_Object) -> bool {
        ((**(key as *const *const HashTableKey_vtable)).IsMatch)(key, rt::same_bytes(value))
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: *mut HashTableKey) -> u32 { HashTableKey::Hash(key) }

    pub const kPrefixSize: i32 = 0;

    /// An 'entry' is essentially a grouped collection of slots. Entries are used
    /// in various ways by the different caches; most store the actual key in the
    /// first entry slot, but it may also be used differently.
    /// Why 3 slots? Because of the eval cache.
    pub const kEntrySize: i32 = 3;

    pub const kMatchNeedsHoleCheck: bool = true;

    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoCellPair {
    pub is_compiled_scope_: IsCompiledScope,
    pub shared_: internal_Tagged_c3d49<SharedFunctionInfo>,
    pub js_function_: internal_Tagged_c3d49<JSFunction>,
}

impl InfoCellPair {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            is_compiled_scope_: IsCompiledScope::new(),
            shared_: <internal_Tagged_c3d49<SharedFunctionInfo>>::new(),
            js_function_: <internal_Tagged_c3d49<JSFunction>>::new(),
        }
    }

    #[inline]
    pub unsafe fn js_function(this: *const Self) -> internal_Tagged_c3d49<JSFunction> { (*this).js_function_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo> { (*this).shared_ }

    #[inline]
    pub unsafe fn has_js_function(this: *const Self) -> bool {
        !(*this).js_function_.base.is_null() && (*this).is_compiled_scope_.is_compiled()
    }

    #[inline]
    pub unsafe fn has_shared(this: *const Self) -> bool {
        // Only return true if SFI is compiled - the bytecode could have been
        // flushed while it's in the compilation cache, and not yet have been
        // removed form the compilation cache.
        !(*this).shared_.base.is_null() && (*this).is_compiled_scope_.is_compiled()
    }
}

/// A lookup result from the compilation cache for scripts. There are three
/// possible states:
///
/// 1. Cache miss: script and toplevel_sfi are both null.
/// 2. Cache hit: script and toplevel_sfi are both non-null. toplevel_sfi is
///    guaranteed to be compiled, and to stay compiled while this lookup result
///    instance is alive.
/// 3. Partial cache hit: script is non-null, but toplevel_sfi is null. The
///    script may contain an uncompiled toplevel SharedFunctionInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheScriptLookupResult {
    pub script_: MaybeHandle<Script>,
    pub toplevel_sfi_: MaybeHandle<SharedFunctionInfo>,
    pub is_compiled_scope_: IsCompiledScope,
}

impl CompilationCacheScriptLookupResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_: MaybeHandle::<Script>::new(),
            toplevel_sfi_: MaybeHandle::<SharedFunctionInfo>::new(),
            is_compiled_scope_: IsCompiledScope::new(),
        }
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> MaybeHandle<Script> { (*this).script_ }

    #[inline]
    pub unsafe fn toplevel_sfi(this: *const Self) -> MaybeHandle<SharedFunctionInfo> { (*this).toplevel_sfi_ }

    #[inline]
    pub unsafe fn is_compiled_scope(this: *const Self) -> IsCompiledScope { (*this).is_compiled_scope_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTable {
    pub base: HashTable<CompilationCacheTable, CompilationCacheShape>,
}
