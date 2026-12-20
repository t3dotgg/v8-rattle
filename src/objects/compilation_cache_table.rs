// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compilation-cache-table-inl.h, src/objects/compilation-cache-table.cc, src/objects/compilation-cache-table.h

use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{AllocationHint, LanguageMode, allocation_type, is_strict};
use crate::src::copies::base::flags::base_Flags_Flag_u32_bca5a;
use crate::src::copies::base::hashing::{hash_combine_u32, hash_combine_usize_u32_i32_i32_i32};
use crate::src::copies::lib::__optional::optional::{optional_Tagged_NativeContext, optional_u32};
use crate::src::copies::lib::__utility::pair::{make_pair_17a1, pair_Tagged_Script_f480};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_CompilationCacheTable, DirectHandle_FixedArray, DirectHandle_JSFunction, DirectHandle_NativeContext,
    DirectHandle_Object, DirectHandle_RegExpData, DirectHandle_Script, DirectHandle_SharedFunctionInfo,
    DirectHandle_String_, DirectHandle_WeakFixedArray, Handle_CompilationCacheTable, Handle_FixedArray, Handle_Object,
    Handle_Script, Handle_SharedFunctionInfo, Handle_String_, handle_Object, handle_Script, handle_SharedFunctionInfo,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Object, MaybeHandle_FixedArray, MaybeHandle_Object, MaybeHandle_Script,
    MaybeHandle_SharedFunctionInfo,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_FixedArray_FixedArray_Tagged, Cast_FixedArray_Object_Tagged, Cast_RegExpDataWrapper_Object_Tagged,
    Cast_Script_HeapObject_Tagged, Cast_SharedFunctionInfo_Object_Tagged, Cast_String__Object_Tagged,
    Cast_String__c240, Cast_WeakFixedArray_Object_Tagged, Cast_WeakFixedArray_daea, Cast_e616,
};
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTableBase, HashTableKey, HashTableKey_vtable, HashTable_88c7};
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray, IsRegExpDataWrapper, IsSharedFunctionInfo, IsString, IsWeakFixedArray,
    IsWeakFixedArray_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, MakeWeak_JSFunction, Tagged_CompilationCacheTable, Tagged_Context, Tagged_FixedArray,
    Tagged_HeapObject, Tagged_JSFunction, Tagged_Map, Tagged_MaybeObject, Tagged_Object, Tagged_Script,
    Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_, Tagged_Union_TheHole_WeakFixedArray,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::isolate::IsolateForSandbox;

impl CompilationCacheTable {
    #[inline]
    pub unsafe fn PrimaryValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_88c7::EntryToIndex(entry).wrapping_add(1) as u32,
        )
    }

    #[inline]
    pub unsafe fn SetPrimaryValueAt(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_88c7::EntryToIndex(entry).wrapping_add(1) as u32,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn EvalJSFunctionsValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Union_TheHole_WeakFixedArray {
        Cast_e616(
            TaggedArrayBase_FixedArray_Object::get(
                &raw const (*this).base.base.base.base,
                HashTable_88c7::EntryToIndex(entry).wrapping_add(2) as u32,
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
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_88c7::EntryToIndex(entry).wrapping_add(2) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }
}

// The key in a script cache is a WeakFixedArray containing a weak pointer to
// the Script. The corresponding value can be either the root SharedFunctionInfo
// or undefined. The purpose of storing the root SharedFunctionInfo as the value
// is to keep it alive, not to save a lookup on the Script. A newly added entry
// always contains the root SharedFunctionInfo. After the root
// SharedFunctionInfo has aged sufficiently, it is replaced with undefined. In
// this way, all strong references to large objects are dropped, but there is
// still a way to get the Script if it happens to still be alive.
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
    pub source_: Handle_String_,
    pub name_: MaybeHandle_Object,
    pub line_offset_: i32,
    pub column_offset_: i32,
    pub origin_options_: ScriptOriginOptions,
    pub host_defined_options_: MaybeHandle_Object,
    pub wrapped_arguments_: MaybeHandle_FixedArray,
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
    pub unsafe fn RegExpHash(string: Tagged_String_, flags: Tagged_Smi) -> u32 {
        Name::EnsureHash(string.op_arrow() as *mut Name).wrapping_add(flags.value() as u32)
    }

    #[inline]
    pub unsafe fn EvalHash(
        source: Tagged_String_,
        shared: Tagged_SharedFunctionInfo,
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
            let script = Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(shared.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            hash ^= Name::EnsureHash(
                Cast_String__c240(Script::source(script.op_arrow()), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *mut Name,
            );
        }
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
                Cast_SharedFunctionInfo_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        // Script.
        if IsWeakFixedArray(object) {
            return Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Cast_WeakFixedArray_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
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
            let re_wrapper = Cast_RegExpDataWrapper_Object_Tagged(object, SourceLocation::CurrentIfDebug());
            let isolate = Isolate::Current();
            let data = RegExpDataWrapper::data(re_wrapper.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
            return Self::RegExpHash(
                RegExpData::original_source(data.op_arrow()),
                Smi::FromInt(RegExpData::flags(data.op_arrow()).to_u32() as i32),
            );
        }
        // Eval: See EvalCacheKey::ToHandle for the encoding.
        let val = Cast_FixedArray_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let source = Cast_String__Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(val.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 1),
            SourceLocation::CurrentIfDebug(),
        );
        let language_unchecked = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            val.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2,
        ));
        let language_mode: LanguageMode = language_unchecked != 0;
        let position = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            val.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            3,
        ));
        let shared =
            TaggedArrayBase_FixedArray_Object::get(val.op_arrow() as *const TaggedArrayBase_FixedArray_Object, 0);
        Self::EvalHash(
            source,
            Cast_SharedFunctionInfo_Object_Tagged(shared, SourceLocation::CurrentIfDebug()),
            language_mode,
            position,
        )
    }
}

impl InfoCellPair {
    #[inline]
    pub unsafe fn new_Isolate_ptr(
        isolate: *mut Isolate,
        shared: Tagged_SharedFunctionInfo,
        js_function: Tagged_JSFunction,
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
    cache: Tagged_CompilationCacheTable,
    cache_entry: InternalIndex,
    native_context: Tagged_Context,
) -> Tagged_JSFunction {
    let obj = CompilationCacheTable::EvalJSFunctionsValueAt(cache.op_arrow(), cache_entry);
    if IsWeakFixedArray_Tagged_HeapObject(obj.base) {
        let literals_map = Cast_WeakFixedArray_daea(obj, SourceLocation::CurrentIfDebug());
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*literals_map.op_arrow()).base.base,
        ));
        for i in 0..length {
            let mut js_function = Tagged_JSFunction::new();
            if {
                let mut t_2 = rt::room!(optional_Tagged_NativeContext);
                TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    literals_map.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    i,
                )
                .base
                .GetHeapObjectIfWeak(&raw mut js_function as *mut Tagged_HeapObject)
                    && {
                        t_2 = JSReceiver::GetCreationContext(&raw const (*js_function.op_arrow()).base.base.base);
                        let this_1 =
                            &raw const (*optional_Tagged_NativeContext::__Cr_value_51438(&raw mut t_2)).base.base;
                        (*this_1).op_eq_1_usize(native_context.base.base)
                    }
            } {
                return js_function;
            }
        }
    }
    Tagged_JSFunction::new()
}

pub unsafe fn AddToJSFunctionMap(
    cache: DirectHandle_CompilationCacheTable,
    cache_entry: InternalIndex,
    js_function: DirectHandle_JSFunction,
) {
    let isolate = Isolate::Current();
    let mut new_js_functions = DirectHandle_WeakFixedArray::new();
    let mut entry = optional_u32::new();
    let obj = Tagged_Object::new_TaggedImpl_1_usize(
        CompilationCacheTable::EvalJSFunctionsValueAt(cache.op_arrow().op_arrow().op_arrow(), cache_entry).base.base,
    );
    if IsTheHole(obj)
        || *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Cast_WeakFixedArray_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
        )) == 0
    {
        new_js_functions = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            1,
            allocation_type::kOld,
        ));
        optional_u32::op_assign_i32_0(&raw mut entry, 0);
    } else {
        let old_js_functions = DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(
            Cast_WeakFixedArray_Object_Tagged(obj, SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*old_js_functions.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let mut i: u32 = 0;
        while i < length {
            if TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                old_js_functions.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                i,
            )
            .base
            .IsCleared()
            {
                new_js_functions = old_js_functions;
                entry = optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !entry.to_bool() {
            // Copy old optimized code map and append one new entry.
            new_js_functions = Factory::CopyWeakFixedArrayAndGrow(Isolate::factory(isolate), old_js_functions, 1);
            entry = optional_u32::new_u32_0(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*old_js_functions.op_arrow().op_arrow().op_arrow()).base.base,
            )));
        }
    }
    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
        new_js_functions.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
        *optional_u32::__Cr_op_deref_7b1ba(&raw mut entry),
        Tagged_MaybeObject::new_Weak_JSFunction(MakeWeak_JSFunction(js_function.op_deref())),
        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
    );
    let old_js_functions = Tagged_Object::new_TaggedImpl_1_usize(
        CompilationCacheTable::EvalJSFunctionsValueAt(cache.op_arrow().op_arrow().op_arrow(), cache_entry).base.base,
    );
    if old_js_functions.base.op_ne_1_usize(new_js_functions.op_deref().base.base) {
        CompilationCacheTable::SetEvalJSFunctionsValueAt(
            cache.op_arrow().op_arrow().op_arrow(),
            cache_entry,
            Tagged_Union_TheHole_WeakFixedArray::new_WeakFixedArray(new_js_functions.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
}

// EvalCacheKeys are used as keys in the eval cache.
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
    pub source_: DirectHandle_String_,
    pub shared_: DirectHandle_SharedFunctionInfo,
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

    // This tuple unambiguously identifies calls to eval() or
    // CreateDynamicFunction() (such as through the Function() constructor).
    // * source is the string passed into eval(). For dynamic functions, this is
    //   the effective source for the function, some of which is implicitly
    //   generated.
    // * shared is the shared function info for the function containing the call
    //   to eval(). for dynamic functions, shared is the native context closure.
    // * When positive, position is the position in the source where eval is
    //   called. When negative, position is the negation of the position in the
    //   dynamic function's effective source where the ')' ends the parameters.
    #[inline]
    pub unsafe fn new(
        source: DirectHandle_String_,
        shared: DirectHandle_SharedFunctionInfo,
        language_mode: LanguageMode,
        position: i32,
    ) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::EvalHash(
                source.op_deref(),
                shared.op_deref(),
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
        let other_array = Cast_FixedArray_Object_Tagged(other, SourceLocation::CurrentIfDebug());
        if (*this).shared_.op_deref().base.base.op_ne_1_usize(
            TaggedArrayBase_FixedArray_Object::get(
                other_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            )
            .base,
        ) {
            return false;
        }
        let language_unchecked = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            other_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            2,
        ));
        let language_mode: LanguageMode = language_unchecked != 0;
        if language_mode != (*this).language_mode_ {
            return false;
        }
        let position = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            other_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            3,
        ));
        if position != (*this).position_ {
            return false;
        }
        let source = Cast_String__Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                other_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        String_::Equals(source.op_arrow(), (*this).source_.op_deref())
    }

    #[inline]
    pub unsafe fn AsHandle(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_Object {
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            4,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            0,
            Tagged_Object::new_TaggedImpl_1_usize((*this).shared_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            1,
            Tagged_Object::new_TaggedImpl_1_usize((*this).source_.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            2,
            Smi::FromEnum_LanguageMode((*this).language_mode_),
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            3,
            Smi::FromInt((*this).position_),
        );
        HeapObject::set_map(
            &raw mut (*array.op_arrow().op_arrow().op_arrow()).base.base.base,
            isolate,
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_cow_array_map()),
        );
        DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(array)
    }
}

// RegExpKey carries the source and flags of a regular expression as key.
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
    pub string_: DirectHandle_String_,
    pub flags_: base_Flags_Flag_u32_bca5a,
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
    pub unsafe fn new(isolate: *mut Isolate, string: DirectHandle_String_, flags: base_Flags_Flag_u32_bca5a) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::RegExpHash(
                string.op_deref(),
                Smi::FromInt(flags.to_u32() as i32),
            )),
            isolate_: isolate,
            string_: string,
            flags_: flags,
        };
        this.base.vptr = &raw const RegExpKey_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    // Rather than storing the key in the hash table, a pointer to the
    // stored value is stored where the key should be.  IsMatch then
    // compares the search key to the found object, rather than comparing
    // a key to a key.
    // TODO(pthier): Loading the data via TrustedPointerTable on every key check
    // is not great.
    #[inline]
    pub unsafe fn IsMatch(this: *mut Self, obj: Tagged_Object) -> bool {
        let val = RegExpDataWrapper::data(
            Cast_RegExpDataWrapper_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
        String_::Equals((*this).string_.op_arrow().op_arrow().op_arrow(), RegExpData::original_source(val.op_arrow()))
            && (*this).flags_.op_eq(RegExpData::flags(val.op_arrow()))
    }
}

pub unsafe fn ScriptHash(
    source: Tagged_String_,
    maybe_name: MaybeDirectHandle_Object,
    line_offset: i32,
    column_offset: i32,
    origin_options: ScriptOriginOptions,
    isolate: *mut Isolate,
) -> Tagged_Smi {
    let mut hash = hash_combine_u32(Name::EnsureHash(source.op_arrow() as *mut Name));
    let mut name = DirectHandle_Object::new();
    if maybe_name.ToHandle_Object(&raw mut name) && IsString(name.op_deref()) {
        hash = hash_combine_usize_u32_i32_i32_i32(
            hash,
            &Name::EnsureHash(
                Cast_String__Object_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow() as *mut Name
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
    // We only reuse a cached function for some script source code if the
    // script originates from the same place. This is to avoid issues
    // when reporting errors, etc.
    pub unsafe fn MatchesScript(this: *mut Self, script: Tagged_Script) -> bool {
        // If the script name isn't set, the boilerplate script should have
        // an undefined name to have the same origin.
        let mut name = Handle_Object::new();
        if !(*this).name_.ToHandle_Object(&raw mut name) {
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
        if !IsString(name.op_deref()) || !IsString(Script::name(script.op_arrow())) {
            return false;
        }
        // Are the origin_options same?
        if (*this).origin_options_.Flags() != Script::origin_options(script.op_arrow()).Flags() {
            return false;
        }
        // Compare the two name strings for equality.
        if !String_::Equals(
            Cast_String__Object_Tagged(name.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            Cast_String__Object_Tagged(Script::name(script.op_arrow()), SourceLocation::CurrentIfDebug()),
        ) {
            return false;
        }
        let mut wrapped_arguments_handle = Handle_FixedArray::new();
        if (*this).wrapped_arguments_.ToHandle_FixedArray(&raw mut wrapped_arguments_handle) {
            if !Script::is_wrapped(script.op_arrow()) {
                return false;
            }
            let wrapped_arguments: Tagged_FixedArray = wrapped_arguments_handle.op_deref();
            let other_wrapped_arguments = Script::wrapped_arguments(script.op_arrow());
            let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*wrapped_arguments.op_arrow()).base.base,
            ));
            if length
                != *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*other_wrapped_arguments.op_arrow()).base.base,
                ))
            {
                return false;
            }
            for i in 0..length {
                let arg = TaggedArrayBase_FixedArray_Object::get(
                    wrapped_arguments.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                let other_arg = TaggedArrayBase_FixedArray_Object::get(
                    other_wrapped_arguments.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                if !String_::Equals(
                    Cast_String__Object_Tagged(arg, SourceLocation::CurrentIfDebug()).op_arrow(),
                    Cast_String__Object_Tagged(other_arg, SourceLocation::CurrentIfDebug()),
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
                .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array().base.base.base)
        {
            return true;
        }
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context
        let mut maybe_host_defined_options = Handle_Object::new();
        if !(*this).host_defined_options_.ToHandle_Object(&raw mut maybe_host_defined_options) {
            maybe_host_defined_options = Handle_Object::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let host_defined_options =
            Cast_FixedArray_Object_Tagged(maybe_host_defined_options.op_deref(), SourceLocation::CurrentIfDebug());
        let script_options = Cast_FixedArray_FixedArray_Tagged(
            Script::host_defined_options(script.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*host_defined_options.op_arrow()).base.base,
        ));
        if length
            != *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*script_options.op_arrow()).base.base,
            ))
        {
            return false;
        }
        for i in 0..length {
            if !Object::StrictEquals(
                TaggedArrayBase_FixedArray_Object::get(
                    host_defined_options.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                TaggedArrayBase_FixedArray_Object::get(
                    script_options.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
        source: Handle_String_,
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
        source: Handle_String_,
        name: MaybeHandle_Object,
        line_offset: i32,
        column_offset: i32,
        origin_options: ScriptOriginOptions,
        host_defined_options: MaybeHandle_Object,
        maybe_wrapped_arguments: MaybeHandle_FixedArray,
        isolate: *mut Isolate,
    ) {
        *(this as *mut HashTableKey) = HashTableKey::new(
            ScriptHash(
                source.op_deref(),
                MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(name),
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
        let other_array = Cast_WeakFixedArray_Object_Tagged(other, SourceLocation::CurrentIfDebug());
        // A hash check can quickly reject many non-matches, even though this step
        // isn't strictly necessary.
        let other_hash = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            other_array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kHash,
        )
        .base
        .ToSmi()
        .value() as u32;
        if other_hash != HashTableKey::Hash(this as *const HashTableKey) {
            return false;
        }
        let mut other_script_object = Tagged_HeapObject::new();
        if !TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            other_array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kWeakScript,
        )
        .base
        .GetHeapObjectIfWeak(&raw mut other_script_object)
        {
            return false;
        }
        let other_script = Cast_Script_HeapObject_Tagged(other_script_object, SourceLocation::CurrentIfDebug());
        let other_source = Cast_String__c240(Script::source(other_script.op_arrow()), SourceLocation::CurrentIfDebug());
        String_::Equals(other_source.op_arrow(), (*this).source_.op_deref()) && Self::MatchesScript(this, other_script)
    }

    pub unsafe fn AsHandle(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: DirectHandle_SharedFunctionInfo,
    ) -> DirectHandle_Object {
        let array = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::kEnd,
            allocation_type::kYoung,
        ));
        TaggedArrayBase_WeakFixedArray_MaybeObject::set_MaybeObject_enable_if_0(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kHash,
            Smi::FromInt(HashTableKey::Hash(this as *const HashTableKey) as i32),
        );
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::kWeakScript,
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(SharedFunctionInfo::script(
                shared.op_arrow().op_arrow().op_arrow(),
            ))),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
        DirectHandle_Object::new_WeakFixedArray(array)
    }
}

impl CompilationCacheScriptLookupResult {
    pub unsafe fn GetRawObjects(this: *const Self) -> pair_Tagged_Script_f480 {
        let mut result = pair_Tagged_Script_f480::new_9a9f();
        let mut script = Handle_Script::new();
        if (*this).script_.ToHandle_Script(&raw mut script) {
            result.first = script.op_deref();
        }
        let mut toplevel_sfi = Handle_SharedFunctionInfo::new();
        if (*this).toplevel_sfi_.ToHandle_SharedFunctionInfo(&raw mut toplevel_sfi) {
            result.second = toplevel_sfi.op_deref();
        }
        result
    }

    pub unsafe fn FromRawObjects(raw: pair_Tagged_Script_f480, isolate: *mut Isolate) -> Self {
        let mut result = Self::new();
        if !raw.first.base.is_null() {
            result.script_ = MaybeHandle_Script::new_Script(handle_Script(raw.first, isolate));
        }
        if !raw.second.base.is_null() {
            result.is_compiled_scope_ = SharedFunctionInfo::is_compiled_scope_Isolate(raw.second.op_arrow(), isolate);
            if result.is_compiled_scope_.is_compiled() {
                result.toplevel_sfi_ = MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                    handle_SharedFunctionInfo(raw.second, isolate),
                );
            }
        }
        result
    }
}

impl CompilationCacheTable {
    pub unsafe fn LookupScript(
        table: DirectHandle_CompilationCacheTable,
        mut src: Handle_String_,
        script_details: *const ScriptDetails,
        isolate: *mut Isolate,
    ) -> CompilationCacheScriptLookupResult {
        src = String_::Flatten_String__Handle(isolate, src, allocation_type::kYoung);
        let mut key = rt::room!(ScriptCacheKey);
        ScriptCacheKey::ctor(&raw mut key, src, script_details, isolate);
        let entry = HashTable_88c7::FindEntry_Isolate(
            table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return CompilationCacheScriptLookupResult::new();
        }
        let key_in_table = HashTable_88c7::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7, entry);
        let script = Cast_Script_HeapObject_Tagged(
            TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                Cast_WeakFixedArray_Object_Tagged(key_in_table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                ScriptCacheKey::kWeakScript,
            )
            .base
            .GetHeapObjectAssumeWeak(),
            SourceLocation::CurrentIfDebug(),
        );
        let obj = Self::PrimaryValueAt(table.op_arrow().op_arrow().op_arrow(), entry);
        let mut toplevel_sfi = Tagged_SharedFunctionInfo::new();
        if !IsUndefined(obj) {
            toplevel_sfi = Cast_SharedFunctionInfo_Object_Tagged(obj, SourceLocation::CurrentIfDebug());
        }
        CompilationCacheScriptLookupResult::FromRawObjects(make_pair_17a1(script, toplevel_sfi), isolate)
    }

    pub unsafe fn LookupEval(
        table: DirectHandle_CompilationCacheTable,
        mut src: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        native_context: DirectHandle_NativeContext,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let empty_result = InfoCellPair::new();
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable_88c7::FindEntry_Isolate(
            table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return empty_result;
        }
        if !IsFixedArray(HashTable_88c7::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7, entry)) {
            return empty_result;
        }
        let obj = Self::PrimaryValueAt(table.op_arrow().op_arrow().op_arrow(), entry);
        if !IsSharedFunctionInfo(obj) {
            return empty_result;
        }
        let js_function =
            SearchLiteralsMap(table.op_deref(), entry, Tagged_Context::new_NativeContext(native_context.op_deref()));
        InfoCellPair::new_Isolate_ptr(
            isolate,
            Cast_SharedFunctionInfo_Object_Tagged(obj, SourceLocation::CurrentIfDebug()),
            js_function,
        )
    }

    pub unsafe fn LookupRegExp(
        this: *mut Self,
        src: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
    ) -> DirectHandle_Object {
        let isolate = Isolate::Current();
        let mut key = RegExpKey::new(isolate, src, flags);
        let entry =
            HashTable_88c7::FindEntry_Isolate(this as *mut HashTable_88c7, isolate, &raw mut key as *mut HashTableKey);
        if entry.is_not_found() {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::PrimaryValueAt(this, entry), isolate)
    }

    pub unsafe fn EnsureScriptTableCapacity(
        isolate: *mut Isolate,
        cache: Handle_CompilationCacheTable,
    ) -> Handle_CompilationCacheTable {
        if HashTable_88c7::HasSufficientCapacityToAdd(cache.op_arrow().op_arrow() as *mut HashTable_88c7, 1) {
            return cache;
        }
        // Before resizing, delete are any entries whose keys contain cleared weak
        // pointers.
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*cache.op_arrow().op_arrow()).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable_88c7::ToKey(cache.op_arrow().op_arrow() as *mut HashTable_88c7, entry, &raw mut key) {
                    break 'next;
                }
                if TaggedArrayBase_WeakFixedArray_MaybeObject::get(
                    Cast_WeakFixedArray_Object_Tagged(key, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
                    ScriptCacheKey::kWeakScript,
                )
                .base
                .IsCleared()
                {
                    Self::RemoveEntry(cache.op_arrow().op_arrow(), entry);
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        HashTable_88c7::EnsureCapacity_Isolate_Handle(isolate, cache, 1, allocation_type::kYoung)
    }

    pub unsafe fn PutScript(
        mut cache: Handle_CompilationCacheTable,
        mut src: Handle_String_,
        maybe_wrapped_arguments: MaybeHandle_FixedArray,
        value: DirectHandle_SharedFunctionInfo,
        isolate: *mut Isolate,
    ) -> DirectHandle_CompilationCacheTable {
        src = String_::Flatten_String__Handle(isolate, src, allocation_type::kYoung);
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(value.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut script_name = MaybeHandle_Object::new();
        if IsString(Script::name(script.op_arrow().op_arrow().op_arrow())) {
            script_name = MaybeHandle_Object::new_Object(handle_Object(
                Script::name(script.op_arrow().op_arrow().op_arrow()),
                isolate,
            ));
        }
        let host_defined_options = Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Script::host_defined_options(script.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut key = rt::room!(ScriptCacheKey);
        ScriptCacheKey::ctor_MaybeHandle_Object(
            &raw mut key,
            src,
            script_name,
            Script::line_offset(script.op_arrow().op_arrow().op_arrow()),
            Script::column_offset(script.op_arrow().op_arrow().op_arrow()),
            Script::origin_options(script.op_arrow().op_arrow().op_arrow()),
            MaybeHandle_Object::new_FixedArray(host_defined_options),
            maybe_wrapped_arguments,
            isolate,
        );
        let k = ScriptCacheKey::AsHandle(&raw mut key, isolate, value);
        // Check whether there is already a matching entry. If so, we must overwrite
        // it. This allows an entry whose value is undefined to upgrade to contain a
        // SharedFunctionInfo.
        let mut entry = HashTable_88c7::FindEntry_Isolate(
            cache.op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        let found_existing: bool = entry.is_found();
        if !found_existing {
            cache = Self::EnsureScriptTableCapacity(isolate, cache);
            entry = HashTable_88c7::FindInsertionEntry_Isolate(
                cache.op_arrow().op_arrow() as *mut HashTable_88c7,
                isolate,
                HashTableKey::Hash(&raw const key.base),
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
        HashTable_88c7::SetKeyAt(
            cache.op_arrow().op_arrow() as *mut HashTable_88c7,
            entry,
            k.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        if !found_existing {
            HashTableBase::ElementAdded(&raw mut (*cache.op_arrow().op_arrow()).base.base);
        }
        DirectHandle_CompilationCacheTable::new_CompilationCacheTable(cache)
    }

    pub unsafe fn UpdateEval(
        table: DirectHandle_CompilationCacheTable,
        mut src: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable_88c7::FindEntry_Isolate(
            table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return;
        }
        if !IsFixedArray(HashTable_88c7::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7, entry)) {
            return;
        }
        let obj = Self::PrimaryValueAt(table.op_arrow().op_arrow().op_arrow(), entry);
        if !IsSharedFunctionInfo(obj) {
            return;
        }
        AddToJSFunctionMap(table, entry, js_function);
    }

    pub unsafe fn PutEval(
        mut cache: DirectHandle_CompilationCacheTable,
        mut src: DirectHandle_String_,
        outer_info: DirectHandle_SharedFunctionInfo,
        js_function: DirectHandle_JSFunction,
        position: i32,
    ) -> DirectHandle_CompilationCacheTable {
        let isolate = Isolate::Current();
        src = String_::Flatten_String__DirectHandle(isolate, src, allocation_type::kYoung);
        let mut key = EvalCacheKey::new(
            src,
            outer_info,
            SharedFunctionInfo::language_mode(
                JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            position,
        );
        // Create a dummy entry to mark that this key has already been inserted once.
        cache = HashTable_88c7::EnsureCapacity_Isolate_DirectHandle(isolate, cache, 1, allocation_type::kYoung);
        let entry = HashTable_88c7::FindInsertionEntry_Isolate(
            cache.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            HashTableKey::Hash(&raw const key.base),
        );
        let k = EvalCacheKey::AsHandle(&raw mut key, isolate);
        HashTable_88c7::SetKeyAt(
            cache.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            entry,
            k.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.op_arrow().op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                JSFunction::shared(js_function.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetEvalJSFunctionsValueAt(
            cache.op_arrow().op_arrow().op_arrow(),
            entry,
            Tagged_Union_TheHole_WeakFixedArray::new_ReadOnly_TheHole(
                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // AddToFeedbackCellsMap may allocate a new sub-array to live in the
        // entry, but it won't change the cache array. Therefore EntryToIndex
        // and entry remains correct.
        AddToJSFunctionMap(cache, entry, js_function);
        HashTableBase::ElementAdded(&raw mut (*cache.op_arrow().op_arrow().op_arrow()).base.base);
        cache
    }

    pub unsafe fn PutRegExp(
        isolate: *mut Isolate,
        mut cache: DirectHandle_CompilationCacheTable,
        src: DirectHandle_String_,
        flags: base_Flags_Flag_u32_bca5a,
        value: DirectHandle_RegExpData,
    ) -> DirectHandle_CompilationCacheTable {
        let key = RegExpKey::new(isolate, src, flags);
        cache = HashTable_88c7::EnsureCapacity_Isolate_DirectHandle(isolate, cache, 1, allocation_type::kYoung);
        let entry = HashTable_88c7::FindInsertionEntry_Isolate(
            cache.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            isolate,
            HashTableKey::Hash(&raw const key.base),
        );
        // We store the value in the key slot, and compare the search key
        // to the stored value with a custom IsMatch function during lookups.
        HashTable_88c7::SetKeyAt(
            cache.op_arrow().op_arrow().op_arrow() as *mut HashTable_88c7,
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(value.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SetPrimaryValueAt(
            cache.op_arrow().op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(
                RegExpData::wrapper(value.op_arrow().op_arrow().op_arrow()).base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        HashTableBase::ElementAdded(&raw mut (*cache.op_arrow().op_arrow().op_arrow()).base.base);
        cache
    }

    pub unsafe fn Remove(this: *mut Self, value: Tagged_Object) {
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*this).base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let entry = InternalIndex::op_deref(&raw mut begin_1);
            if Self::PrimaryValueAt(this, entry).base.op_eq_1_usize(value.base) {
                Self::RemoveEntry(this, entry);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn RemoveEntry(this: *mut Self, entry: InternalIndex) {
        let entry_index = HashTable_88c7::EntryToIndex(entry);
        let the_hole_value = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        for i in 0..HashTable_88c7::kEntrySize {
            TaggedArrayBase_FixedArray_Object::set(
                &raw mut (*this).base.base.base.base,
                entry_index.wrapping_add(i) as u32,
                the_hole_value,
                SKIP_WRITE_BARRIER,
            );
        }
        HashTableBase::ElementRemoved(&raw mut (*this).base.base);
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

    // An 'entry' is essentially a grouped collection of slots. Entries are used
    // in various ways by the different caches; most store the actual key in the
    // first entry slot, but it may also be used differently.
    // Why 3 slots? Because of the eval cache.
    pub const kEntrySize: i32 = 3;

    pub const kMatchNeedsHoleCheck: bool = true;

    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoCellPair {
    pub is_compiled_scope_: IsCompiledScope,
    pub shared_: Tagged_SharedFunctionInfo,
    pub js_function_: Tagged_JSFunction,
}

impl InfoCellPair {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            is_compiled_scope_: IsCompiledScope::new(),
            shared_: Tagged_SharedFunctionInfo::new(),
            js_function_: Tagged_JSFunction::new(),
        }
    }

    #[inline]
    pub unsafe fn js_function(this: *const Self) -> Tagged_JSFunction { (*this).js_function_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> Tagged_SharedFunctionInfo { (*this).shared_ }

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

// A lookup result from the compilation cache for scripts. There are three
// possible states:
//
// 1. Cache miss: script and toplevel_sfi are both null.
// 2. Cache hit: script and toplevel_sfi are both non-null. toplevel_sfi is
//    guaranteed to be compiled, and to stay compiled while this lookup result
//    instance is alive.
// 3. Partial cache hit: script is non-null, but toplevel_sfi is null. The
//    script may contain an uncompiled toplevel SharedFunctionInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheScriptLookupResult {
    pub script_: MaybeHandle_Script,
    pub toplevel_sfi_: MaybeHandle_SharedFunctionInfo,
    pub is_compiled_scope_: IsCompiledScope,
}

impl CompilationCacheScriptLookupResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_: MaybeHandle_Script::new(),
            toplevel_sfi_: MaybeHandle_SharedFunctionInfo::new(),
            is_compiled_scope_: IsCompiledScope::new(),
        }
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> MaybeHandle_Script { (*this).script_ }

    #[inline]
    pub unsafe fn toplevel_sfi(this: *const Self) -> MaybeHandle_SharedFunctionInfo { (*this).toplevel_sfi_ }

    #[inline]
    pub unsafe fn is_compiled_scope(this: *const Self) -> IsCompiledScope { (*this).is_compiled_scope_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTable {
    pub base: HashTable_88c7,
}
