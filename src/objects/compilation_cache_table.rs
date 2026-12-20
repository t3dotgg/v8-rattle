// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compilation-cache-table-inl.h, src/objects/compilation-cache-table.cc, src/objects/compilation-cache-table.h

use std::ptr;
use crate::include::v8_message::ScriptOriginOptions;
use crate::lib::optional::optional;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{hash_combine_with_5_args, hash_combine_with_arg};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::globals::{
    AllocationHint, AllocationType, HeapObjectReferenceType, LANGUAGE_MODE_SIZE, LanguageMode, is_strict,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{BaseShape, Hash, HashTable, HashTableBase, HashTableKey, IsMatch};
use crate::src::objects::heap_object::{
    HeapObject, is_fixed_array, is_regexp_data_wrapper, is_shared_function_info, is_string, is_weak_fixed_array,
    is_weak_fixed_array_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_regexp::{JSRegExpFlag, RegExpData, RegExpDataWrapper};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{HashForObject, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak, make_weak_heap_object,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_native_context_heap_object, src::objects::oddball_predicates::is_the_hole_tagged,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheShape {
    pub _empty: u8,
}

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn is_match(key: *mut HashTableKey, value: TaggedObject) -> bool { HashTableKey::is_match(key, value) }

    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: *mut HashTableKey) -> u32 { HashTableKey::hash(key) }

    pub const PREFIX_SIZE: i32 = 0;

    /// An 'entry' is essentially a grouped collection of slots. Entries are used
    /// in various ways by the different caches; most store the actual key in the
    /// first entry slot, but it may also be used differently.
    /// Why 3 slots? Because of the eval cache.
    pub const ENTRY_SIZE: i32 = 3;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = true;

    pub const DO_HASH_SPREADING: bool = false;

    pub const HASH_BITS: u32 = 0;
}

rt::forward!(CompilationCacheShape as IsMatch<*mut HashTableKey>: is_match(key: *mut HashTableKey, value: TaggedObject) -> bool = Self::is_match);
rt::forward!(CompilationCacheShape as Hash<*mut HashTableKey>: hash(roots: ReadOnlyRoots, key: *mut HashTableKey) -> u32 = Self::hash);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoCellPair {
    pub is_compiled_scope: IsCompiledScope,
    pub shared: Tagged<SharedFunctionInfo>,
    pub js_function: Tagged<JSFunction>,
}

impl InfoCellPair {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { is_compiled_scope: IsCompiledScope::new(), shared: Tagged::new(), js_function: Tagged::new() }
    }

    #[inline]
    // DCHECK(is_compiled_scope.is_compiled());
    pub unsafe fn js_function(this: *const Self) -> Tagged<JSFunction> { (*this).js_function }

    #[inline]
    // DCHECK(is_compiled_scope.is_compiled());
    pub unsafe fn shared(this: *const Self) -> Tagged<SharedFunctionInfo> { (*this).shared }

    #[inline]
    pub unsafe fn has_js_function(this: *const Self) -> bool {
        !(*this).js_function.base.is_null() && (*this).is_compiled_scope.is_compiled()
    }

    #[inline]
    pub unsafe fn has_shared(this: *const Self) -> bool {
        // Only return true if SFI is compiled - the bytecode could have been
        // flushed while it's in the compilation cache, and not yet have been
        // removed form the compilation cache.
        !(*this).shared.base.is_null() && (*this).is_compiled_scope.is_compiled()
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
    pub script: MaybeHandle<Script>,
    pub toplevel_sfi: MaybeHandle<SharedFunctionInfo>,
    pub is_compiled_scope: IsCompiledScope,
}

impl CompilationCacheScriptLookupResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { script: MaybeHandle::new(), toplevel_sfi: MaybeHandle::new(), is_compiled_scope: IsCompiledScope::new() }
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> MaybeHandle<Script> { (*this).script }

    #[inline]
    pub unsafe fn toplevel_sfi(this: *const Self) -> MaybeHandle<SharedFunctionInfo> { (*this).toplevel_sfi }

    #[inline]
    pub unsafe fn is_compiled_scope(this: *const Self) -> IsCompiledScope { (*this).is_compiled_scope }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTable {
    pub base: HashTable<CompilationCacheTable, CompilationCacheShape>,
}

impl CompilationCacheTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn primary_value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(1) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_primary_value_at(
        this: *mut Self,
        entry: InternalIndex,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(1) as u32,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn eval_js_functions_value_at(
        this: *mut Self,
        entry: InternalIndex,
    ) -> TaggedUnion<Union<TheHole, WeakFixedArray>> {
        const { assert!(CompilationCacheShape::ENTRY_SIZE == 3) };
        cast::<Union<TheHole, WeakFixedArray>, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(2) as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_eval_js_functions_value_at(
        this: *mut Self,
        entry: InternalIndex,
        value: TaggedUnion<Union<TheHole, WeakFixedArray>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base,
            HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(2) as u32,
            TaggedObject::from_tagged_impl(value.base.base),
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
pub struct ScriptCacheKey {
    pub base: HashTableKey,
    pub source: Handle<String>,
    pub name: MaybeHandle<Object>,
    pub line_offset: i32,
    pub column_offset: i32,
    pub origin_options: ScriptOriginOptions,
    pub host_defined_options: MaybeHandle<Object>,
    pub wrapped_arguments: MaybeHandle<FixedArray>,
    pub isolate: *mut Isolate,
}

impl ScriptCacheKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashTableKey::destroy(this as *mut HashTableKey); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptCacheKeyIndex {
    Hash,
    WeakScript,
    End,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCacheKeyVtable {
    pub is_match: unsafe fn(*mut ScriptCacheKey, usize) -> bool,
    pub destroy: unsafe fn(*mut ScriptCacheKey),
    pub delete: unsafe fn(*mut ScriptCacheKey),
}

pub static SCRIPT_CACHE_KEY_VTABLE: rt::Const<(rt::VTable<ScriptCacheKeyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptCacheKeyVtable {
        is_match: |p0, p1| unsafe { ScriptCacheKey::is_match(p0, rt::same_bytes(p1)) },
        destroy: ScriptCacheKey::destroy,
        delete: |p0| unsafe {
            ScriptCacheKey::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn regexp_hash(string: Tagged<String>, flags: TaggedSmi) -> u32 {
        Name::ensure_hash(string.arrow() as *mut Name).wrapping_add(flags.value() as u32)
    }

    #[inline]
    pub unsafe fn eval_hash(
        source: Tagged<String>,
        shared: Tagged<SharedFunctionInfo>,
        language_mode: LanguageMode,
        position: i32,
    ) -> u32 {
        let mut hash = Name::ensure_hash(source.arrow() as *mut Name);
        if SharedFunctionInfo::has_source_code(shared.arrow()) {
            // Instead of using the SharedFunctionInfo pointer in the hash
            // code computation, we use a combination of the hash of the
            // script source code and the start position of the calling scope.
            // We do this to ensure that the cache entries can survive garbage
            // collection.
            let script = cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(shared.arrow()));
            hash ^= Name::ensure_hash(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(Script::source(script.arrow())).arrow()
                    as *mut Name,
            );
        }
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) {
            hash ^= 0x8000;
        }
        hash = hash.wrapping_add(position as u32);
        hash
    }

    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 {
        // Eval: The key field contains the hash as a Number.
        if is_number(object) {
            return rt::f64_to_u32(Object::number_value_object(object));
        }
        // Code: The key field contains the SFI key.
        if is_shared_function_info(object) {
            return SharedFunctionInfo::hash(
                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(object).arrow(),
            );
        }
        // Script.
        if is_weak_fixed_array(object) {
            return Smi::to_int(TaggedObject::from_tagged_impl(
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(object).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    ScriptCacheKeyIndex::Hash as u32,
                )
                .base
                .to_smi()
                .base,
            )) as u32;
        }
        // RegExpData: The key field (and the value field) contains the RegExpData
        // object.
        if is_regexp_data_wrapper(object) {
            let re_wrapper = cast::<RegExpDataWrapper, Object, _, Tagged<RegExpDataWrapper>>(object);
            let isolate = Isolate::Current();
            let data = RegExpDataWrapper::data(re_wrapper.arrow(), IsolateForSandbox::new(isolate));
            return Self::regexp_hash(
                RegExpData::original_source(data.arrow()),
                Smi::from_int(RegExpData::flags(data.arrow()).to_mask_type() as i32),
            );
        }
        // Eval: See EvalCacheKey::ToHandle for the encoding.
        let val = cast::<FixedArray, Object, _, Tagged<FixedArray>>(object);
        // DCHECK_EQ(val->map(), roots.fixed_cow_array_map());
        // DCHECK_EQ(4u, val->ulength().value());
        let source = cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
            val.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1,
        ));
        let language_unchecked = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            val.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
        ));
        // DCHECK(is_valid_language_mode(language_unchecked));
        let language_mode = LanguageMode::from_raw((language_unchecked != 0) as u8);
        let position = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            val.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3,
        ));
        let shared =
            <TaggedArrayBase<FixedArray, Object>>::get(val.arrow() as *const TaggedArrayBase<FixedArray, Object>, 0);
        Self::eval_hash(source, cast::<SharedFunctionInfo, Object, _, _>(shared), language_mode, position)
    }
}

rt::forward!(CompilationCacheShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 = Self::hash_for_object);

impl InfoCellPair {
    #[inline]
    pub unsafe fn with_isolate(
        isolate: *mut Isolate,
        shared: Tagged<SharedFunctionInfo>,
        js_function: Tagged<JSFunction>,
    ) -> Self {
        Self {
            is_compiled_scope: if !shared.base.is_null() {
                SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow(), isolate)
            } else {
                IsCompiledScope::new()
            },
            shared,
            js_function,
        }
    }
}

pub unsafe fn search_literals_map(
    cache: Tagged<CompilationCacheTable>,
    cache_entry: InternalIndex,
    native_context: Tagged<Context>,
) -> Tagged<JSFunction> {
    rt::dcheck!(is_native_context_heap_object(native_context.base));
    let obj = CompilationCacheTable::eval_js_functions_value_at(cache.arrow(), cache_entry);
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    rt::dcheck!(is_the_hole_tagged(obj.base) || is_weak_fixed_array_heap_object(obj.base));
    if is_weak_fixed_array_heap_object(obj.base) {
        let literals_map = cast::<WeakFixedArray, Union<TheHole, WeakFixedArray>, _, Tagged<WeakFixedArray>>(obj);
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            literals_map.arrow() as *const FixedArrayBase
        ));
        for i in 0..length {
            // DCHECK(literals_map->get(i).IsWeakOrCleared());
            let mut js_function = <Tagged<JSFunction>>::new();
            if {
                let mut t = rt::room!(optional<Tagged<NativeContext>>);
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    literals_map.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i,
                )
                .base
                .get_heap_object_if_weak_weak(&raw mut js_function as *mut TaggedHeapObject)
                    && {
                        t = JSReceiver::get_creation_context(js_function.arrow() as *const JSReceiver);
                        let object = &raw const (*optional::value_move(&raw mut t)).base.base;
                        let a = native_context.base.base;
                        (*object).eq(a)
                    }
            } {
                return js_function;
            }
        }
    }
    Tagged::new()
}

pub unsafe fn add_to_js_function_map(
    cache: DirectHandle<CompilationCacheTable>,
    cache_entry: InternalIndex,
    js_function: DirectHandle<JSFunction>,
) {
    let isolate = Isolate::Current();
    let mut new_js_functions = DirectHandle::<WeakFixedArray>::new();
    let mut entry = optional::<u32>::new_2();
    let obj = TaggedObject::from_tagged_impl(
        CompilationCacheTable::eval_js_functions_value_at(cache.arrow().arrow().arrow(), cache_entry).base.base,
    );
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    rt::dcheck!(is_the_hole_object(obj) || is_weak_fixed_array(obj));
    if is_the_hole_object(obj)
        || *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(obj).arrow() as *const FixedArrayBase,
        )) == 0
    {
        new_js_functions = DirectHandle::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Old,
        ));
        optional::<u32>::assign_value_u32(&raw mut entry, 0);
    } else {
        let old_js_functions =
            DirectHandle::with_object(cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(obj), isolate);
        // Can we reuse an entry?
        // DCHECK(!entry);
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            old_js_functions.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let mut i: u32 = 0;
        while i < length {
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                old_js_functions.arrow().arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                i,
            )
            .base
            .is_cleared_weak()
            {
                new_js_functions = old_js_functions;
                entry = optional::from_value_ref(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !entry.to_bool() {
            // Copy old optimized code map and append one new entry.
            new_js_functions = Factory::copy_weak_fixed_array_and_grow(Isolate::factory(isolate), old_js_functions, 1);
            entry = optional::from_value(*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                old_js_functions.arrow().arrow().arrow() as *const FixedArrayBase,
            )));
        }
    }
    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
        new_js_functions.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
        *optional::deref_mut(&raw mut entry),
        TaggedUnion::from_tagged_weak(make_weak(js_function.deref())),
        DEFAULT_MODE,
    );
    let old_js_functions = TaggedObject::from_tagged_impl(
        CompilationCacheTable::eval_js_functions_value_at(cache.arrow().arrow().arrow(), cache_entry).base.base,
    );
    if old_js_functions.base.ne(new_js_functions.deref().base.base) {
        CompilationCacheTable::set_eval_js_functions_value_at(
            cache.arrow().arrow().arrow(),
            cache_entry,
            TaggedUnion::from_tagged(new_js_functions.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}

/// EvalCacheKeys are used as keys in the eval cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalCacheKey {
    pub base: HashTableKey,
    pub source: DirectHandle<String>,
    pub shared: DirectHandle<SharedFunctionInfo>,
    pub language_mode: LanguageMode,
    pub position: i32,
}

impl EvalCacheKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashTableKey::destroy(this as *mut HashTableKey); }

    /// This tuple unambiguously identifies calls to eval() or
    /// create_dynamic_function() (such as through the Function() constructor).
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
        source: DirectHandle<String>,
        shared: DirectHandle<SharedFunctionInfo>,
        language_mode: LanguageMode,
        position: i32,
    ) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::eval_hash(
                source.deref(),
                shared.deref(),
                language_mode,
                position,
            )),
            source,
            shared,
            language_mode,
            position,
        };
        this.base.vptr = rt::table!(EVAL_CACHE_KEY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn is_match(this: *mut Self, other: TaggedObject) -> bool {
        let other_array = cast::<FixedArray, Object, _, Tagged<FixedArray>>(other);
        // DCHECK(IsSharedFunctionInfo(other_array->get(0)));
        if (*this).shared.deref().base.base.ne(<TaggedArrayBase<FixedArray, Object>>::get(
            other_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        )
        .base)
        {
            return false;
        }
        let language_unchecked = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            other_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
        ));
        // DCHECK(is_valid_language_mode(language_unchecked));
        let language_mode = LanguageMode::from_raw((language_unchecked != 0) as u8);
        if language_mode != (*this).language_mode {
            return false;
        }
        let position = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            other_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            3,
        ));
        if position != (*this).position {
            return false;
        }
        let source = cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
            other_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            1,
        ));
        String::equals(source.arrow(), (*this).source.deref())
    }

    #[inline]
    pub unsafe fn as_handle(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<Object> {
        let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            4,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            0,
            TaggedObject::from_tagged_impl((*this).shared.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            1,
            TaggedObject::from_tagged_impl((*this).source.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            2,
            Smi::from_enum_language_mode((*this).language_mode),
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            3,
            Smi::from_int((*this).position),
        );
        HeapObject::set_map(
            array.arrow().arrow().arrow() as *mut HeapObject,
            isolate,
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
        );
        DirectHandle::from_direct_handle_fixed_array(array)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvalCacheKeyVtable {
    pub is_match: unsafe fn(*mut EvalCacheKey, usize) -> bool,
    pub destroy: unsafe fn(*mut EvalCacheKey),
    pub delete: unsafe fn(*mut EvalCacheKey),
}

pub static EVAL_CACHE_KEY_VTABLE: rt::Const<(rt::VTable<EvalCacheKeyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvalCacheKeyVtable {
        is_match: |p0, p1| unsafe { EvalCacheKey::is_match(p0, rt::same_bytes(p1)) },
        destroy: EvalCacheKey::destroy,
        delete: |p0| unsafe {
            EvalCacheKey::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// RegExpKey carries the source and flags of a regular expression as key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpKey {
    pub base: HashTableKey,
    pub isolate: *mut Isolate,
    pub string: DirectHandle<String>,
    pub flags: Flags<JSRegExpFlag, u32>,
}

impl RegExpKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashTableKey::destroy(this as *mut HashTableKey); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, string: DirectHandle<String>, flags: Flags<JSRegExpFlag, u32>) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::regexp_hash(
                string.deref(),
                Smi::from_int(flags.to_mask_type() as i32),
            )),
            isolate,
            string,
            flags,
        };
        this.base.vptr = rt::table!(REGEXP_KEY_VTABLE);
        this
    }

    /// Rather than storing the key in the hash table, a pointer to the
    /// stored value is stored where the key should be.  IsMatch then
    /// compares the search key to the found object, rather than comparing
    /// a key to a key.
    /// TODO(pthier): Loading the data via TrustedPointerTable on every key check
    /// is not great.
    #[inline]
    pub unsafe fn is_match(this: *mut Self, obj: TaggedObject) -> bool {
        let val = RegExpDataWrapper::data(
            cast::<RegExpDataWrapper, Object, _, Tagged<RegExpDataWrapper>>(obj).arrow(),
            IsolateForSandbox::new((*this).isolate),
        );
        String::equals((*this).string.arrow().arrow().arrow(), RegExpData::original_source(val.arrow()))
            && (*this).flags.eq(RegExpData::flags(val.arrow()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpKeyVtable {
    pub is_match: unsafe fn(*mut RegExpKey, usize) -> bool,
    pub destroy: unsafe fn(*mut RegExpKey),
    pub delete: unsafe fn(*mut RegExpKey),
}

pub static REGEXP_KEY_VTABLE: rt::Const<(rt::VTable<RegExpKeyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RegExpKeyVtable {
        is_match: |p0, p1| unsafe { RegExpKey::is_match(p0, rt::same_bytes(p1)) },
        destroy: RegExpKey::destroy,
        delete: |p0| unsafe {
            RegExpKey::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub unsafe fn script_hash(
    source: Tagged<String>,
    maybe_name: MaybeDirectHandle<Object>,
    line_offset: i32,
    column_offset: i32,
    origin_options: ScriptOriginOptions,
    isolate: *mut Isolate,
) -> TaggedSmi {
    let mut hash = hash_combine_with_arg::<u32>(Name::ensure_hash(source.arrow() as *mut Name));
    let mut name = DirectHandle::<Object>::new();
    if maybe_name.to_handle(&raw mut name) && is_string(name.deref_object()) {
        hash = hash_combine_with_5_args(
            hash,
            &Name::ensure_hash(cast::<String, Object, _, Tagged<String>>(name.deref_object()).arrow() as *mut Name),
            &raw const line_offset,
            &raw const column_offset,
            &origin_options.flags(),
        );
    }
    // The upper bits of the hash are discarded so that the value fits in a Smi.
    Smi::from31_bit_pattern((hash & !(1u32 << 31) as usize) as i32)
}

impl ScriptCacheKey {
    /// We only reuse a cached function for some script source code if the
    /// script originates from the same place. This is to avoid issues
    /// when reporting errors, etc.
    pub unsafe fn matches_script(this: *mut Self, script: Tagged<Script>) -> bool {
        // If the script name isn't set, the boilerplate script should have
        // an undefined name to have the same origin.
        let mut name = Handle::<Object>::new();
        if !(*this).name.to_handle(&raw mut name) {
            return is_undefined_object(Script::name(script.arrow()));
        }
        // Do the fast bailout checks first.
        if (*this).line_offset != Script::line_offset(script.arrow()) {
            return false;
        }
        if (*this).column_offset != Script::column_offset(script.arrow()) {
            return false;
        }
        // Check that both names are strings. If not, no match.
        if !is_string(name.deref_object()) || !is_string(Script::name(script.arrow())) {
            return false;
        }
        // Are the origin_options same?
        if (*this).origin_options.flags() != Script::origin_options(script.arrow()).flags() {
            return false;
        }
        // Compare the two name strings for equality.
        if !String::equals(
            cast::<String, Object, _, Tagged<String>>(name.deref_object()).arrow(),
            cast::<String, Object, _, _>(Script::name(script.arrow())),
        ) {
            return false;
        }
        let mut wrapped_arguments_handle = Handle::<FixedArray>::new();
        if (*this).wrapped_arguments.to_handle(&raw mut wrapped_arguments_handle) {
            if !Script::is_wrapped(script.arrow()) {
                return false;
            }
            let wrapped_arguments = wrapped_arguments_handle.deref();
            let other_wrapped_arguments = Script::wrapped_arguments(script.arrow());
            let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                wrapped_arguments.arrow() as *const FixedArrayBase
            ));
            if length
                != *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    other_wrapped_arguments.arrow() as *const FixedArrayBase
                ))
            {
                return false;
            }
            for i in 0..length {
                let arg = <TaggedArrayBase<FixedArray, Object>>::get(
                    wrapped_arguments.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                let other_arg = <TaggedArrayBase<FixedArray, Object>>::get(
                    other_wrapped_arguments.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                rt::dcheck!(is_string(arg));
                rt::dcheck!(is_string(other_arg));
                if !String::equals(
                    cast::<String, Object, _, Tagged<String>>(arg).arrow(),
                    cast::<String, Object, _, _>(other_arg),
                ) {
                    return false;
                }
            }
        } else if Script::is_wrapped(script.arrow()) {
            return false;
        }
        // Don't compare host options if the script was deserialized because we didn't
        // serialize host options (see CodeSerializer::serialize_object_impl())
        if Script::deserialized(script.arrow())
            && Script::host_defined_options(script.arrow()).base.base.eq(ReadOnlyRoots::from_isolate((*this).isolate)
                .empty_fixed_array()
                .base
                .base
                .base)
        {
            return true;
        }
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context
        let mut maybe_host_defined_options = Handle::<Object>::new();
        if !(*this).host_defined_options.to_handle(&raw mut maybe_host_defined_options) {
            maybe_host_defined_options = Handle::<Object>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let host_defined_options =
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(maybe_host_defined_options.deref_object());
        let script_options =
            cast::<FixedArray, FixedArray, _, Tagged<FixedArray>>(Script::host_defined_options(script.arrow()));
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            host_defined_options.arrow() as *const FixedArrayBase
        ));
        if length
            != *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                script_options.arrow() as *const FixedArrayBase
            ))
        {
            return false;
        }
        for i in 0..length {
            // host-defined options is a v8::PrimitiveArray.
            // DCHECK(is_primitive(host_defined_options->get(i)));
            // DCHECK(is_primitive(script_options->get(i)));
            if !Object::strict_equals(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    host_defined_options.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                <TaggedArrayBase<FixedArray, Object>>::get(
                    script_options.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
            ) {
                return false;
            }
        }
        true
    }

    pub unsafe fn construct(
        this: *mut Self,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        isolate: *mut Isolate,
    ) {
        Self::construct_with_name(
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

    pub unsafe fn construct_with_name(
        this: *mut Self,
        source: Handle<String>,
        name: MaybeHandle<Object>,
        line_offset: i32,
        column_offset: i32,
        origin_options: ScriptOriginOptions,
        host_defined_options: MaybeHandle<Object>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        isolate: *mut Isolate,
    ) {
        *(this as *mut HashTableKey) = HashTableKey::new(
            script_hash(
                source.deref(),
                MaybeDirectHandle::from_maybe_handle(name),
                line_offset,
                column_offset,
                origin_options,
                isolate,
            )
            .value() as u32,
        );
        (*this).base.vptr = rt::table!(SCRIPT_CACHE_KEY_VTABLE);
        (*this).source = source;
        (*this).name = name;
        (*this).line_offset = line_offset;
        (*this).column_offset = column_offset;
        (*this).origin_options = origin_options;
        (*this).host_defined_options = host_defined_options;
        (*this).wrapped_arguments = maybe_wrapped_arguments;
        (*this).isolate = isolate;
        // DCHECK(Smi::is_valid(static_cast<int>(Hash())));
    }

    pub unsafe fn is_match(this: *mut Self, other: TaggedObject) -> bool {
        rt::dcheck!(is_weak_fixed_array(other));
        let other_array = cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(other);
        // DCHECK_EQ(other_array->ulength().value(), kEnd);
        // A hash check can quickly reject many non-matches, even though this step
        // isn't strictly necessary.
        let other_hash = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            other_array.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptCacheKeyIndex::Hash as u32,
        )
        .base
        .to_smi()
        .value() as u32;
        if other_hash != HashTableKey::hash(this as *const HashTableKey) {
            return false;
        }
        let mut other_script_object = TaggedHeapObject::new();
        if !<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
            other_array.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptCacheKeyIndex::WeakScript as u32,
        )
        .base
        .get_heap_object_if_weak_weak(&raw mut other_script_object)
        {
            return false;
        }
        let other_script = cast::<Script, HeapObject, _, Tagged<Script>>(other_script_object);
        let other_source =
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(Script::source(other_script.arrow()));
        String::equals(other_source.arrow(), (*this).source.deref()) && Self::matches_script(this, other_script)
    }

    pub unsafe fn as_handle(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object> {
        let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ScriptCacheKeyIndex::End as u32,
            AllocationType::Young,
        ));
        // Any SharedFunctionInfo being stored in the script cache should have a
        // Script.
        // DCHECK(is_script(shared->script()));
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set(
            array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptCacheKeyIndex::Hash as u32,
            Smi::from_int(HashTableKey::hash(this as *const HashTableKey) as i32),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow().arrow().arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, ScriptCacheKeyIndex::WeakScript as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow()))), DEFAULT_MODE);
        DirectHandle::<Object>::from_direct_handle_weak_fixed_array(array)
    }
}

impl CompilationCacheScriptLookupResult {
    pub unsafe fn get_raw_objects(this: *const Self) -> pair<Tagged<Script>, Tagged<SharedFunctionInfo>> {
        let mut result = pair::<Tagged<Script>, Tagged<SharedFunctionInfo>>::new();
        let mut script = Handle::<Script>::new();
        if (*this).script.to_handle(&raw mut script) {
            result.first = script.deref();
        }
        let mut toplevel_sfi = Handle::<SharedFunctionInfo>::new();
        if (*this).toplevel_sfi.to_handle(&raw mut toplevel_sfi) {
            result.second = toplevel_sfi.deref();
        }
        result
    }

    pub unsafe fn from_raw_objects(
        raw: pair<Tagged<Script>, Tagged<SharedFunctionInfo>>,
        isolate: *mut Isolate,
    ) -> Self {
        let mut result = Self::new();
        if !raw.first.base.is_null() {
            result.script = MaybeHandle::<Script>::from_handle(handle::<Script, Tagged<Script>>(raw.first, isolate));
        }
        if !raw.second.base.is_null() {
            result.is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(raw.second.arrow(), isolate);
            if result.is_compiled_scope.is_compiled() {
                result.toplevel_sfi =
                    MaybeHandle::<SharedFunctionInfo>::from_handle(handle::<
                        SharedFunctionInfo,
                        Tagged<SharedFunctionInfo>,
                    >(raw.second, isolate));
            }
        }
        result
    }
}

impl CompilationCacheTable {
    /// The 'script' cache contains SharedFunctionInfos. Once a root
    /// SharedFunctionInfo has become old enough that its bytecode is flushed, the
    /// entry is still present and can be used to get the Script.
    pub unsafe fn lookup_script(
        table: DirectHandle<Self>,
        mut src: Handle<String>,
        script_details: *const ScriptDetails,
        isolate: *mut Isolate,
    ) -> CompilationCacheScriptLookupResult {
        src = String::flatten_isolate::<_, Handle<ConsString>>(isolate, src, AllocationType::Young);
        rt::local!(key = ScriptCacheKey::construct(src, script_details, isolate));
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK },
            CompilationCacheShape,
            CompilationCacheShape,
        >(
            table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return CompilationCacheScriptLookupResult::new();
        }
        let key_in_table =
            HashTable::key_at::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>, entry);
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(key_in_table).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                ScriptCacheKeyIndex::WeakScript as u32,
            )
            .base
            .get_heap_object_assume_weak_weak(),
        );
        let obj = Self::primary_value_at(table.arrow().arrow().arrow(), entry);
        let mut toplevel_sfi = <Tagged<SharedFunctionInfo>>::new();
        if !is_undefined_object(obj) {
            toplevel_sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(obj);
            // DCHECK_EQ(toplevel_sfi->script(), script);
        }
        CompilationCacheScriptLookupResult::from_raw_objects(make_pair(script, toplevel_sfi), isolate)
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
    pub unsafe fn lookup_eval(
        table: DirectHandle<Self>,
        mut src: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        native_context: DirectHandle<NativeContext>,
        language_mode: LanguageMode,
        position: i32,
    ) -> InfoCellPair {
        let empty_result = InfoCellPair::new();
        let isolate = Isolate::Current();
        src = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK },
            CompilationCacheShape,
            CompilationCacheShape,
        >(
            table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return empty_result;
        }
        if !is_fixed_array(HashTable::key_at::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>, entry
        )) {
            return empty_result;
        }
        let obj = Self::primary_value_at(table.arrow().arrow().arrow(), entry);
        if !is_shared_function_info(obj) {
            return empty_result;
        }
        const { assert!(CompilationCacheShape::ENTRY_SIZE == 3) };
        let js_function = search_literals_map(table.deref(), entry, Tagged::from_tagged(native_context.deref()));
        InfoCellPair::with_isolate(isolate, cast::<SharedFunctionInfo, Object, _, _>(obj), js_function)
    }

    /// The RegExp cache contains RegExpData objects.
    pub unsafe fn lookup_regexp(
        this: *mut Self,
        src: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> DirectHandle<Object> {
        let isolate = Isolate::Current();
        let mut key = RegExpKey::new(isolate, src, flags);
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK },
            CompilationCacheShape,
            CompilationCacheShape,
        >(
            this as *mut HashTable<Self, CompilationCacheShape>, isolate, &raw mut key as *mut HashTableKey
        );
        if entry.is_not_found() {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        DirectHandle::<Object>::with_object_object(Self::primary_value_at(this, entry), isolate)
    }

    pub unsafe fn ensure_script_table_capacity(isolate: *mut Isolate, cache: Handle<Self>) -> Handle<Self> {
        if HashTable::has_sufficient_capacity_to_add(
            cache.arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            1,
        ) {
            return cache;
        }
        // Before resizing, delete are any entries whose keys contain cleared weak
        // pointers.
        let mut range = HashTableBase::iterate_entries(cache.arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let mut key = TaggedObject::new();
                if !HashTable::to_key::<
                    { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                    { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
                    BaseShape<*mut HashTableKey>,
                >(
                    cache.arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>, entry, &raw mut key
                ) {
                    break 'next;
                }
                if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(key).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    ScriptCacheKeyIndex::WeakScript as u32,
                )
                .base
                .is_cleared_weak()
                {
                    // DCHECK(IsUndefined(cache->primary_value_at(entry)));
                    Self::remove_entry(cache.arrow().arrow(), entry);
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        HashTable::<Self, CompilationCacheShape>::ensure_capacity(isolate, cache, 1, AllocationType::Young)
    }

    pub unsafe fn put_script(
        mut cache: Handle<Self>,
        mut src: Handle<String>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        value: DirectHandle<SharedFunctionInfo>,
        isolate: *mut Isolate,
    ) -> DirectHandle<Self> {
        src = String::flatten_isolate::<_, Handle<ConsString>>(isolate, src, AllocationType::Young);
        let script = DirectHandle::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(value.arrow().arrow().arrow())),
            isolate,
        );
        let mut script_name = MaybeHandle::<Object>::new();
        if is_string(Script::name(script.arrow().arrow().arrow())) {
            script_name = MaybeHandle::<Object>::from_handle(handle::<Object, TaggedObject>(
                Script::name(script.arrow().arrow().arrow()),
                isolate,
            ));
        }
        let host_defined_options =
            Handle::with_object(Script::host_defined_options(script.arrow().arrow().arrow()), isolate);
        rt::local!(
            key = ScriptCacheKey::construct_with_name(
                src,
                script_name,
                Script::line_offset(script.arrow().arrow().arrow()),
                Script::column_offset(script.arrow().arrow().arrow()),
                Script::origin_options(script.arrow().arrow().arrow()),
                MaybeHandle::<Object>::from_handle(host_defined_options),
                maybe_wrapped_arguments,
                isolate
            )
        );
        let k = ScriptCacheKey::as_handle(key, isolate, value);
        // Check whether there is already a matching entry. If so, we must overwrite
        // it. This allows an entry whose value is undefined to upgrade to contain a
        // SharedFunctionInfo.
        let mut entry =
            HashTable::find_entry::<
                _,
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
                { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK },
                CompilationCacheShape,
                CompilationCacheShape,
            >(
                cache.arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>, isolate, key as *mut HashTableKey
            );
        let found_existing = entry.is_found();
        if !found_existing {
            cache = Self::ensure_script_table_capacity(isolate, cache);
            entry = HashTable::find_insertion_entry::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(
                cache.arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
                isolate,
                HashTableKey::hash(key as *const HashTableKey),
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
        HashTable::set_key_at::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            cache.arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            k.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_primary_value_at(
            cache.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(value.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !found_existing {
            HashTableBase::element_added(cache.arrow().arrow() as *mut HashTableBase);
        }
        DirectHandle::from_handle(cache)
    }

    /// Adds a new native-context-specific feedback back to an existing entry.
    /// Bails out if no existing entry was found.
    pub unsafe fn update_eval(
        table: DirectHandle<Self>,
        mut src: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        language_mode: LanguageMode,
        position: i32,
    ) {
        let isolate = Isolate::Current();
        src = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = HashTable::find_entry::<
            _,
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK },
            CompilationCacheShape,
            CompilationCacheShape,
        >(
            table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            &raw mut key as *mut HashTableKey,
        );
        if entry.is_not_found() {
            return;
        }
        if !is_fixed_array(HashTable::key_at::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            table.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>, entry
        )) {
            return;
        }
        let obj = Self::primary_value_at(table.arrow().arrow().arrow(), entry);
        if !is_shared_function_info(obj) {
            return;
        }
        add_to_js_function_map(table, entry, js_function);
    }

    pub unsafe fn put_eval(
        mut cache: DirectHandle<Self>,
        mut src: DirectHandle<String>,
        outer_info: DirectHandle<SharedFunctionInfo>,
        js_function: DirectHandle<JSFunction>,
        position: i32,
    ) -> DirectHandle<Self> {
        let isolate = Isolate::Current();
        src = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(
            src,
            outer_info,
            SharedFunctionInfo::language_mode(JSFunction::shared(js_function.arrow().arrow().arrow()).arrow()),
            position,
        );
        // Create a dummy entry to mark that this key has already been inserted once.
        cache = HashTable::<Self, CompilationCacheShape>::ensure_capacity_direct_handle(
            isolate,
            cache,
            1,
            AllocationType::Young,
        );
        let entry = HashTable::find_insertion_entry::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            cache.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            HashTableKey::hash(&raw const key.base),
        );
        let k = EvalCacheKey::as_handle(&raw mut key, isolate);
        HashTable::set_key_at::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            cache.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            k.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_primary_value_at(
            cache.arrow().arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(JSFunction::shared(js_function.arrow().arrow().arrow()).base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_eval_js_functions_value_at(
            cache.arrow().arrow().arrow(),
            entry,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // AddToFeedbackCellsMap may allocate a new sub-array to live in the
        // entry, but it won't change the cache array. Therefore entry_to_index
        // and entry remains correct.
        add_to_js_function_map(cache, entry, js_function);
        HashTableBase::element_added(cache.arrow().arrow().arrow() as *mut HashTableBase);
        cache
    }

    pub unsafe fn put_regexp(
        isolate: *mut Isolate,
        mut cache: DirectHandle<Self>,
        src: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        value: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let key = RegExpKey::new(isolate, src, flags);
        cache = HashTable::<Self, CompilationCacheShape>::ensure_capacity_direct_handle(
            isolate,
            cache,
            1,
            AllocationType::Young,
        );
        let entry = HashTable::find_insertion_entry::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            cache.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            isolate,
            HashTableKey::hash(&raw const key.base),
        );
        // We store the value in the key slot, and compare the search key
        // to the stored value with a custom IsMatch function during lookups.
        HashTable::set_key_at::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(
            cache.arrow().arrow().arrow() as *mut HashTable<Self, CompilationCacheShape>,
            entry,
            TaggedObject::from_tagged_impl(RegExpData::wrapper(value.arrow().arrow().arrow()).base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_primary_value_at(
            cache.arrow().arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(RegExpData::wrapper(value.arrow().arrow().arrow()).base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        HashTableBase::element_added(cache.arrow().arrow().arrow() as *mut HashTableBase);
        cache
    }

    pub unsafe fn remove(this: *mut Self, value: TaggedObject) {
        let mut range = HashTableBase::iterate_entries(&raw const (*this).base.base);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let entry = InternalIndex::deref(&raw mut begin);
            if Self::primary_value_at(this, entry).base.eq(value.base) {
                Self::remove_entry(this, entry);
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    pub unsafe fn remove_entry(this: *mut Self, entry: InternalIndex) {
        let entry_index = HashTable::<Self, CompilationCacheShape>::entry_to_index::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(entry);
        let the_hole_value = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        for i in 0..HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                &raw mut (*this).base.base.base.base,
                entry_index.wrapping_add(i) as u32,
                the_hole_value,
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        }
        HashTableBase::element_removed(&raw mut (*this).base.base);
        // This table does not shrink upon deletion. The script cache depends on that
        // fact, because ensure_script_table_capacity calls remove_entry at a time when
        // shrinking the table would be counterproductive.
    }
}
