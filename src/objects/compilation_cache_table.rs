// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/compilation-cache-table-inl.h, src/objects/compilation-cache-table.cc, src/objects/compilation-cache-table.h

use std::ptr;
use crate::include::v8_message::ScriptOriginOptions;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{hash_combine_with_5_args, hash_combine_with_arg};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, HeapObjectReferenceType, LANGUAGE_MODE_SIZE, LanguageMode, is_strict,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, WeakFixedArray};
use crate::src::objects::hash_table::{BaseShape, Hash, HashTable, HashTableKey, IsMatch};
use crate::src::objects::heap_object::{
    CastTraitsFixedArray, HeapObject, is_fixed_array, is_regexp_data_wrapper, is_shared_function_info, is_string,
    is_weak_fixed_array, is_weak_fixed_array_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_regexp::{JSRegExpFlag, RegExpData, RegExpDataWrapper};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{HashForObject, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak, make_weak_heap_object,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_hasher::get_usable_rapid_hash;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::fixed_array::TaggedArrayBase, src::objects::heap_object::is_native_context_heap_object,
    src::objects::map::is_primitive, src::objects::oddball_predicates::is_the_hole_tagged,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheShape {
    pub _empty: u8,
}

/// The elements of a key of the eval cache.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvalKeyIndex {
    OuterInfo,
    Source,
    LanguageMode,
    Position,
    /// Whether this source was needed again after it was compiled.
    UsedAgain,
    Hash,
    EvalKeyLength,
}

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn is_match(key: Ptr<HashTableKey>, value: TaggedObject) -> bool { key.is_match(value) }

    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: Ptr<HashTableKey>) -> u32 { key.hash() }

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

rt::forward!(CompilationCacheShape as IsMatch<Ptr<HashTableKey>>: is_match(key: Ptr<HashTableKey>, value: TaggedObject) -> bool = Self::is_match);
rt::forward!(CompilationCacheShape as Hash<Ptr<HashTableKey>>: hash(roots: ReadOnlyRoots, key: Ptr<HashTableKey>) -> u32 = Self::hash);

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
    pub unsafe fn js_function(&self) -> Tagged<JSFunction> { self.js_function }

    #[inline]
    // DCHECK(is_compiled_scope.is_compiled());
    pub unsafe fn shared(&self) -> Tagged<SharedFunctionInfo> { self.shared }

    #[inline]
    pub unsafe fn has_js_function(&self) -> bool {
        !self.js_function.base.is_null() && self.is_compiled_scope.is_compiled()
    }

    #[inline]
    pub unsafe fn has_shared(&self) -> bool {
        // Only return true if SFI is compiled - the bytecode could have been
        // flushed while it's in the compilation cache, and not yet have been
        // removed form the compilation cache.
        !self.shared.base.is_null() && self.is_compiled_scope.is_compiled()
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
    pub unsafe fn script(&self) -> MaybeHandle<Script> { self.script }

    #[inline]
    pub unsafe fn toplevel_sfi(&self) -> MaybeHandle<SharedFunctionInfo> { self.toplevel_sfi }

    #[inline]
    pub unsafe fn is_compiled_scope(&self) -> IsCompiledScope { self.is_compiled_scope }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTable {
    pub base: HashTable<CompilationCacheTable, CompilationCacheShape>,
}

rt::derives!(CompilationCacheTable, base: HashTable<CompilationCacheTable, CompilationCacheShape>);

impl CompilationCacheTable {
    /// The hash of an entry that left the eval cache survives this many GCs.
    pub const HASH_GENERATIONS: i32 = 10;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn primary_value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(1) as u32,
        )
    }

    #[inline]
    pub unsafe fn set_primary_value_at(&self, entry: InternalIndex, value: TaggedObject, mode: WriteBarrierMode) {
        self.set_value(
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
        &self,
        entry: InternalIndex,
    ) -> TaggedUnion<Union<TheHole, WeakFixedArray>> {
        const { assert!(CompilationCacheShape::ENTRY_SIZE == 3) };
        cast::<Union<TheHole, WeakFixedArray>, Object, _, _>(
            self.get(
                HashTable::<Self, CompilationCacheShape>::entry_to_index::<
                    { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
                    { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
                >(entry)
                .wrapping_add(2) as u32,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_eval_js_functions_value_at(
        &self,
        entry: InternalIndex,
        value: TaggedUnion<Union<TheHole, WeakFixedArray>>,
        mode: WriteBarrierMode,
    ) {
        self.set_value(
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
    pub source: Handle_2<String>,
    pub name: MaybeHandle<Object>,
    pub line_offset: i32,
    pub column_offset: i32,
    pub origin_options: ScriptOriginOptions,
    pub host_defined_options: MaybeHandle<Object>,
    pub wrapped_arguments: MaybeHandle<FixedArray>,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(ScriptCacheKey, base: HashTableKey);

impl ScriptCacheKey {
    #[inline]
    pub unsafe fn destroy(&self) { HashTableKey::destroy(self); }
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
        is_match: |p0, p1| unsafe { (*p0).is_match(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl CompilationCacheShape {
    #[inline]
    pub unsafe fn regexp_hash(string: Tagged<String>, flags: TaggedSmi) -> u32 {
        string.ensure_hash().wrapping_add(flags.value() as u32)
    }

    /// The source has to be flat.
    #[inline]
    pub unsafe fn eval_hash(
        source: Tagged<String>,
        shared: Tagged<SharedFunctionInfo>,
        language_mode: LanguageMode,
        position: i32,
    ) -> u32 {
        let length = source.length();
        let mut hash: u32 = if length > String::MAX_HASH_CALC_LENGTH {
            // The hash of such a string is only its length. That isn't enough here,
            // where a hash alone tells whether a source comes again.
            let no_gc = DisallowGarbageCollection::new();
            let seed = HashSeed::from_read_only_roots(get_read_only_roots());
            rt::local!(FlatContent, mut content = source.get_flat_content(no_gc.p()));
            if content.is_one_byte() {
                get_usable_rapid_hash(
                    content.to_one_byte_vector().begin(),
                    length,
                    seed.seed(),
                    seed.secret(),
                    Ptr::null(),
                )
            } else {
                get_usable_rapid_hash(content.to_uc16_vector().begin(), length, seed.seed(), seed.secret(), Ptr::null())
            }
        } else {
            source.ensure_hash()
        };
        if shared.has_source_code() {
            // Instead of using the SharedFunctionInfo pointer in the hash
            // code computation, we use a combination of the hash of the
            // script source code and the start position of the calling scope.
            // We do this to ensure that the cache entries can survive garbage
            // collection.
            let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
            hash ^= cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()).ensure_hash();
        }
        const { assert!(LANGUAGE_MODE_SIZE == 2) };
        if is_strict(language_mode) {
            hash ^= 0x8000;
        }
        hash = hash.wrapping_add(position as u32);
        // The hash alone can be the key of an entry. It fits into a Smi, so that no
        // allocation is needed to make it one during a garbage collection.
        hash & Smi::MAX_VALUE as u32
    }

    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 {
        // Eval: The key field contains the hash as a Number.
        if is_number(object) {
            return rt::f64_to_u32(Object::number_value_object(object));
        }
        // Code: The key field contains the SFI key.
        if is_shared_function_info(object) {
            return cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(object).hash();
        }
        // Script.
        if is_weak_fixed_array(object) {
            return Smi::to_int(TaggedObject::from_tagged_impl(
                cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(object)
                    .get(ScriptCacheKeyIndex::Hash as u32)
                    .to_smi()
                    .base,
            )) as u32;
        }
        // RegExpData: The key field (and the value field) contains the RegExpData
        // object.
        if is_regexp_data_wrapper(object) {
            let re_wrapper = cast::<RegExpDataWrapper, Object, _, Tagged<RegExpDataWrapper>>(object);
            let isolate = Isolate::Current();
            let data = re_wrapper.data(IsolateForSandbox::from_isolate(isolate));
            return Self::regexp_hash(data.original_source(), Smi::from_int(data.flags().to_mask_type() as i32));
        }
        // Eval: See EvalCacheKey::AsHandle for the encoding.
        let val = cast::<FixedArray, Object, _, Tagged<FixedArray>>(object);
        // DCHECK_EQ(uint32_t{EvalKeyLength}, val->ulength().value());
        Smi::to_int(val.get(EvalKeyIndex::Hash as u32)) as u32
    }
}

rt::forward!(CompilationCacheShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 = Self::hash_for_object);

impl InfoCellPair {
    #[inline]
    pub unsafe fn with_isolate(
        isolate: Ptr<Isolate>,
        shared: Tagged<SharedFunctionInfo>,
        js_function: Tagged<JSFunction>,
    ) -> Self {
        Self {
            is_compiled_scope: if !shared.base.is_null() {
                shared.is_compiled_scope_isolate(isolate)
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
    let obj = cache.eval_js_functions_value_at(cache_entry);
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    rt::dcheck!(is_the_hole_tagged(obj.base) || is_weak_fixed_array_heap_object(obj.base));
    if is_weak_fixed_array_heap_object(obj.base) {
        let literals_map = cast::<WeakFixedArray, Union<TheHole, WeakFixedArray>, _, Tagged<WeakFixedArray>>(obj);
        let length = *Ptr::to(&mut literals_map.ulength()).value_move();
        for i in 0..length {
            rt::dcheck!(
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(&literals_map, i).base.is_weak_or_cleared_weak()
            );
            let mut js_function = <Tagged<JSFunction>>::new();
            if {
                let mut t = rt::room!(optional_3<Tagged<NativeContext>>);
                literals_map.get(i).get_heap_object_if_weak_weak(js_function.p().cast()) && {
                    t = js_function.get_creation_context();
                    let object = t.value_move().base.base.p();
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
    let mut new_js_functions = <DirectHandle<WeakFixedArray>>::new();
    let mut entry = optional_2::<u32>::new();
    let obj = TaggedObject::from_tagged_impl(cache.eval_js_functions_value_at(cache_entry).base.base);
    // Check that there's no confusion between FixedArray and WeakFixedArray (the
    // object used to be a FixedArray here).
    rt::dcheck!(is_the_hole_object(obj) || is_weak_fixed_array(obj));
    if is_the_hole_object(obj)
        || *Ptr::to(&mut cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(obj).ulength()).value_move() == 0
    {
        new_js_functions =
            <DirectHandle<WeakFixedArray>>::from_handle(isolate.factory().new_weak_fixed_array(1, AllocationType::Old));
        entry.assign_value(0);
    } else {
        let old_js_functions = <DirectHandle<WeakFixedArray>>::with_object(
            cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(obj),
            isolate,
        );
        // Can we reuse an entry?
        // DCHECK(!entry);
        let length = *Ptr::to(&mut old_js_functions.ulength()).value_move();
        let mut i: u32 = 0;
        while i < length {
            if old_js_functions.get(i).is_cleared_weak() {
                new_js_functions = old_js_functions;
                entry = optional_2::from_value_2(i);
                break;
            }
            i = i.wrapping_add(1);
        }
        if !entry.to_bool() {
            // Copy old optimized code map and append one new entry.
            new_js_functions = isolate.factory().copy_weak_fixed_array_and_grow(old_js_functions, 1);
            entry = optional_2::from_value(*Ptr::to(&mut old_js_functions.ulength()).value_move());
        }
    }
    new_js_functions.set_value(
        *entry.deref_mut(),
        TaggedUnion::from_tagged_weak(make_weak(js_function.deref())),
        DEFAULT_MODE,
    );
    let old_js_functions = TaggedObject::from_tagged_impl(cache.eval_js_functions_value_at(cache_entry).base.base);
    if old_js_functions.ne(new_js_functions.deref().base.base) {
        cache.set_eval_js_functions_value_at(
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

rt::derives!(EvalCacheKey, base: HashTableKey);

impl EvalCacheKey {
    #[inline]
    pub unsafe fn destroy(&self) { HashTableKey::destroy(self); }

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
        this.vptr = Ptr::new(rt::table!(EVAL_CACHE_KEY_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn is_match(&self, other: TaggedObject) -> bool {
        // The hash of an entry that isn't there any more.
        if is_smi_object(other) {
            return Smi::to_int(other) as u32 == self.hash();
        }
        let other_array = cast::<FixedArray, Object, _, Tagged<FixedArray>>(other);
        rt::dcheck!(is_shared_function_info(<TaggedArrayBase<FixedArray, Object>>::get(
            &other_array,
            EvalKeyIndex::OuterInfo as u32
        )));
        if Smi::to_int(other_array.get(EvalKeyIndex::Hash as u32)) as u32 != self.hash() {
            return false;
        }
        if self.shared.deref().base.base.ne(other_array.get(EvalKeyIndex::OuterInfo as u32).base) {
            return false;
        }
        let language_unchecked = Smi::to_int(other_array.get(EvalKeyIndex::LanguageMode as u32));
        // DCHECK(is_valid_language_mode(language_unchecked));
        let language_mode = LanguageMode::from_raw((language_unchecked != 0) as u8);
        if language_mode != self.language_mode {
            return false;
        }
        let position = Smi::to_int(other_array.get(EvalKeyIndex::Position as u32));
        if position != self.position {
            return false;
        }
        let source = cast::<String, Object, _, Tagged<String>>(other_array.get(EvalKeyIndex::Source as u32));
        source.equals(self.source.deref())
    }

    #[inline]
    pub unsafe fn as_handle(&self, isolate: Ptr<Isolate>) -> DirectHandle<FixedArray> {
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            EvalKeyIndex::EvalKeyLength as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        array.set_value(
            EvalKeyIndex::OuterInfo as u32,
            TaggedObject::from_tagged_impl(self.shared.deref().base.base),
            DEFAULT_MODE,
        );
        array.set_value(
            EvalKeyIndex::Source as u32,
            TaggedObject::from_tagged_impl(self.source.deref().base.base),
            DEFAULT_MODE,
        );
        array.set(EvalKeyIndex::LanguageMode as u32, Smi::from_enum_language_mode(self.language_mode));
        array.set(EvalKeyIndex::Position as u32, Smi::from_int(self.position));
        array.set(EvalKeyIndex::UsedAgain as u32, Smi::zero());
        array.set(EvalKeyIndex::Hash as u32, Smi::from_int(self.hash() as i32));
        array
    }

    #[inline]
    pub unsafe fn is_used_again(array: Tagged<FixedArray>) -> bool {
        array.get(EvalKeyIndex::UsedAgain as u32).ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn set_used_again(array: Tagged<FixedArray>) {
        array.set(EvalKeyIndex::UsedAgain as u32, Smi::from_int(1));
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
        is_match: |p0, p1| unsafe { (*p0).is_match(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// RegExpKey carries the source and flags of a regular expression as key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpKey {
    pub base: HashTableKey,
    pub isolate: Ptr<Isolate>,
    pub string: DirectHandle<String>,
    pub flags: Flags<JSRegExpFlag, u32>,
}

rt::derives!(RegExpKey, base: HashTableKey);

impl RegExpKey {
    #[inline]
    pub unsafe fn destroy(&self) { HashTableKey::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, string: DirectHandle<String>, flags: Flags<JSRegExpFlag, u32>) -> Self {
        let mut this = Self {
            base: HashTableKey::new(CompilationCacheShape::regexp_hash(
                string.deref(),
                Smi::from_int(flags.to_mask_type() as i32),
            )),
            isolate,
            string,
            flags,
        };
        this.vptr = Ptr::new(rt::table!(REGEXP_KEY_VTABLE));
        this
    }

    /// Rather than storing the key in the hash table, a pointer to the
    /// stored value is stored where the key should be.  IsMatch then
    /// compares the search key to the found object, rather than comparing
    /// a key to a key.
    /// TODO(pthier): Loading the data via TrustedPointerTable on every key check
    /// is not great.
    #[inline]
    pub unsafe fn is_match(&self, obj: TaggedObject) -> bool {
        let val = cast::<RegExpDataWrapper, Object, _, Tagged<RegExpDataWrapper>>(obj)
            .data(IsolateForSandbox::from_isolate(self.isolate));
        self.string.arrow().arrow().arrow().equals(val.original_source()) && self.flags.eq(val.flags())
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
        is_match: |p0, p1| unsafe { (*p0).is_match(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub unsafe fn script_hash(
    source: Tagged<String>,
    maybe_name: MaybeDirectHandle<Object>,
    line_offset: i32,
    column_offset: i32,
    origin_options: ScriptOriginOptions,
    isolate: Ptr<Isolate>,
) -> TaggedSmi {
    let mut hash = hash_combine_with_arg(source.ensure_hash());
    let mut name = DirectHandle::<Object, Handle<Object>>::new();
    if maybe_name.to_handle_direct_handle_ptr(name.p()) && is_string(name.deref_object()) {
        hash = hash_combine_with_5_args(
            hash,
            Ptr::to(&mut cast::<String, Object, _, Tagged<String>>(name.deref_object()).ensure_hash()),
            line_offset.p(),
            column_offset.p(),
            Ptr::to(&mut origin_options.flags()),
        );
    }
    // The upper bits of the hash are discarded so that the value fits in a Smi.
    Smi::from31_bit_pattern((hash & !(1u32 << 31) as usize) as i32)
}

impl ScriptCacheKey {
    /// We only reuse a cached function for some script source code if the
    /// script originates from the same place. This is to avoid issues
    /// when reporting errors, etc.
    pub unsafe fn matches_script(&self, script: Tagged<Script>) -> bool {
        // If the script name isn't set, the boilerplate script should have
        // an undefined name to have the same origin.
        let mut name = Handle::<Object>::new();
        if !self.name.to_handle_2(name.p()) {
            return is_undefined_object(script.name());
        }
        // Do the fast bailout checks first.
        if self.line_offset != script.line_offset() {
            return false;
        }
        if self.column_offset != script.column_offset() {
            return false;
        }
        // Check that both names are strings. If not, no match.
        if !is_string(name.deref_object()) || !is_string(script.name()) {
            return false;
        }
        // Are the origin_options same?
        if self.origin_options.flags() != script.origin_options().flags() {
            return false;
        }
        // Compare the two name strings for equality.
        if !cast::<String, Object, _, Tagged<String>>(name.deref_object())
            .equals(cast::<String, Object, _, _>(script.name()))
        {
            return false;
        }
        let mut wrapped_arguments_handle = Handle_2::<FixedArray>::new();
        if self.wrapped_arguments.to_handle(wrapped_arguments_handle.p()) {
            if !script.is_wrapped() {
                return false;
            }
            let wrapped_arguments = wrapped_arguments_handle.deref();
            let other_wrapped_arguments = script.wrapped_arguments();
            let length = *Ptr::to(&mut wrapped_arguments.ulength()).value_move();
            if length != *Ptr::to(&mut other_wrapped_arguments.ulength()).value_move() {
                return false;
            }
            for i in 0..length {
                let arg = wrapped_arguments.get(i);
                let other_arg = other_wrapped_arguments.get(i);
                rt::dcheck!(is_string(arg));
                rt::dcheck!(is_string(other_arg));
                if !cast::<String, Object, _, Tagged<String>>(arg).equals(cast::<String, Object, _, _>(other_arg)) {
                    return false;
                }
            }
        } else if script.is_wrapped() {
            return false;
        }
        // Don't compare host options if the script was deserialized because we didn't
        // serialize host options (see CodeSerializer::serialize_object_impl())
        if script.deserialized()
            && script.host_defined_options().base.base.eq(ReadOnlyRoots::from_isolate(self.isolate)
                .empty_fixed_array()
                .base
                .base
                .base)
        {
            return true;
        }
        // TODO(cbruni, chromium:1244145): Remove once migrated to the context
        let mut maybe_host_defined_options = Handle::<Object>::new();
        if !self.host_defined_options.to_handle_2(maybe_host_defined_options.p()) {
            maybe_host_defined_options = Handle::<Object>::from_handle(self.isolate.factory().empty_fixed_array());
        }
        let host_defined_options =
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(maybe_host_defined_options.deref_object());
        let script_options = cast::<FixedArray, FixedArray, _, Tagged<FixedArray>>(script.host_defined_options());
        let length = *Ptr::to(&mut host_defined_options.ulength()).value_move();
        if length != *Ptr::to(&mut script_options.ulength()).value_move() {
            return false;
        }
        for i in 0..length {
            // host-defined options is a v8::PrimitiveArray.
            rt::dcheck!(is_primitive(<TaggedArrayBase<FixedArray, Object>>::get(&host_defined_options, i)));
            rt::dcheck!(is_primitive(<TaggedArrayBase<FixedArray, Object>>::get(&script_options, i)));
            if !Object::strict_equals(host_defined_options.get(i), script_options.get(i)) {
                return false;
            }
        }
        true
    }

    pub unsafe fn construct(
        &self,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        isolate: Ptr<Isolate>,
    ) {
        self.construct_with_name(
            source,
            script_details.name_obj,
            script_details.line_offset,
            script_details.column_offset,
            script_details.origin_options,
            script_details.host_defined_options,
            script_details.wrapped_arguments,
            isolate,
        );
    }

    pub unsafe fn construct_with_name(
        &self,
        source: Handle_2<String>,
        name: MaybeHandle<Object>,
        line_offset: i32,
        column_offset: i32,
        origin_options: ScriptOriginOptions,
        host_defined_options: MaybeHandle<Object>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        isolate: Ptr<Isolate>,
    ) {
        *self.p().cast::<HashTableKey>().m() = HashTableKey::new(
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
        self.m().vptr = Ptr::new(rt::table!(SCRIPT_CACHE_KEY_VTABLE));
        self.m().source = source;
        self.m().name = name;
        self.m().line_offset = line_offset;
        self.m().column_offset = column_offset;
        self.m().origin_options = origin_options;
        self.m().host_defined_options = host_defined_options;
        self.m().wrapped_arguments = maybe_wrapped_arguments;
        self.m().isolate = isolate;
        // DCHECK(Smi::is_valid(static_cast<int>(Hash())));
    }

    pub unsafe fn is_match(&self, other: TaggedObject) -> bool {
        rt::dcheck!(is_weak_fixed_array(other));
        let other_array = cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(other);
        // DCHECK_EQ(other_array->ulength().value(), kEnd);
        // A hash check can quickly reject many non-matches, even though this step
        // isn't strictly necessary.
        let other_hash = other_array.get(ScriptCacheKeyIndex::Hash as u32).to_smi().value() as u32;
        if other_hash != self.hash() {
            return false;
        }
        let mut other_script_object = TaggedHeapObject::new();
        if !other_array
            .get(ScriptCacheKeyIndex::WeakScript as u32)
            .get_heap_object_if_weak_weak(other_script_object.p())
        {
            return false;
        }
        let other_script = cast::<Script, HeapObject, _, Tagged<Script>>(other_script_object);
        let other_source = cast::<String, Union<String, Undefined>, _, Tagged<String>>(other_script.source());
        other_source.equals(self.source.deref()) && self.matches_script(other_script)
    }

    pub unsafe fn as_handle(
        &self,
        isolate: Ptr<Isolate>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let array = <DirectHandle<WeakFixedArray>>::from_handle(
            isolate.factory().new_weak_fixed_array(ScriptCacheKeyIndex::End as u32, AllocationType::Young),
        );
        // Any SharedFunctionInfo being stored in the script cache should have a
        // Script.
        // DCHECK(is_script(shared->script()));
        array.set(ScriptCacheKeyIndex::Hash as u32, Smi::from_int(self.hash() as i32));
        array.set_value(ScriptCacheKeyIndex::WeakScript as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(shared.script())), DEFAULT_MODE);
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_weak_fixed_array(array)
    }
}

impl CompilationCacheScriptLookupResult {
    pub unsafe fn get_raw_objects(&self) -> pair<Tagged<Script>, Tagged<SharedFunctionInfo>> {
        let mut result = pair::<Tagged<Script>, Tagged<SharedFunctionInfo>>::new();
        let mut script = Handle_2::<Script>::new();
        if self.script.to_handle(script.p()) {
            result.first = script.deref();
        }
        let mut toplevel_sfi = Handle_2::<SharedFunctionInfo>::new();
        if self.toplevel_sfi.to_handle(toplevel_sfi.p()) {
            result.second = toplevel_sfi.deref();
        }
        result
    }

    pub unsafe fn from_raw_objects(
        raw: pair<Tagged<Script>, Tagged<SharedFunctionInfo>>,
        isolate: Ptr<Isolate>,
    ) -> Self {
        let mut result = Self::new();
        if !raw.first.base.is_null() {
            result.script = MaybeHandle::<Script>::from_handle(handle::<_, Handle_2<Script>>(raw.first, isolate));
        }
        if !raw.second.base.is_null() {
            result.is_compiled_scope = raw.second.is_compiled_scope_isolate(isolate);
            if result.is_compiled_scope.is_compiled() {
                result.toplevel_sfi =
                    MaybeHandle::<SharedFunctionInfo>::from_handle(handle::<_, Handle_2<SharedFunctionInfo>>(
                        raw.second, isolate,
                    ));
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
        mut src: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        isolate: Ptr<Isolate>,
    ) -> CompilationCacheScriptLookupResult {
        src = String::flatten_isolate_string_handle(isolate, src, AllocationType::Young);
        rt::local!(key = ScriptCacheKey::construct(src, script_details, isolate));
        let entry = table.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.cast());
        if entry.is_not_found() {
            return CompilationCacheScriptLookupResult::new();
        }
        let key_in_table = table.key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry);
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(
            cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(key_in_table)
                .get(ScriptCacheKeyIndex::WeakScript as u32)
                .get_heap_object_assume_weak_weak(),
        );
        let obj = table.primary_value_at(entry);
        let mut toplevel_sfi = <Tagged<SharedFunctionInfo>>::new();
        if !is_undefined_object(obj) {
            toplevel_sfi = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(obj);
            // DCHECK_EQ(toplevel_sfi->script(), script);
        }
        CompilationCacheScriptLookupResult::from_raw_objects(
            make_pair::<Ptr<Tagged<Script>>, Ptr<Tagged<SharedFunctionInfo>>, _, _, _, _>(script, toplevel_sfi),
            isolate,
        )
    }

    /// Eval code gets cached at once, but only what was needed a second time
    /// survives the next garbage collection. {Age} replaces an entry that no
    /// lookup has found by the hash of its key, mapped to a lifetime count. On
    /// each call to {Age} all such lifetimes get reduced, and the hashes removed
    /// once they reach zero. If a put is called while such a hash is live in the
    /// cache, the hash gets replaced by an actual cache entry, which then stays
    /// until its bytecode is flushed. This avoids memory leaks due to caching of
    /// eval strings that are never needed later: each entry keeps its source and
    /// all functions in it.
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
        src = String::flatten_isolate_string_direct_handle(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = table.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.p().cast());
        if entry.is_not_found() {
            return empty_result;
        }
        let mut found_key = <Tagged<FixedArray>>::new();
        if !try_cast::<FixedArray, Object, _, _, CastTraitsImpl<FixedArray>, CastTraitsFixedArray, (), _, CastTraitsFixedArray, (), _, _, _, _>(table.key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry), found_key.p()) {
            return empty_result;
        }
        let obj = table.primary_value_at(entry);
        if !is_shared_function_info(obj) {
            return empty_result;
        }
        EvalCacheKey::set_used_again(found_key);
        const { assert!(CompilationCacheShape::ENTRY_SIZE == 3) };
        let js_function = search_literals_map(table.deref(), entry, Tagged::from_tagged(native_context.deref()));
        InfoCellPair::with_isolate(isolate, cast::<SharedFunctionInfo, Object, _, _>(obj), js_function)
    }

    /// The RegExp cache contains RegExpData objects.
    pub unsafe fn lookup_regexp(
        &self,
        src: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
    ) -> DirectHandle<Object, Handle<Object>> {
        let isolate = Isolate::Current();
        let mut key = RegExpKey::new(isolate, src, flags);
        let entry = self.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.p().cast());
        if entry.is_not_found() {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        DirectHandle::<Object, Handle<Object>>::with_object_object(self.primary_value_at(entry), isolate)
    }

    pub unsafe fn ensure_script_table_capacity(isolate: Ptr<Isolate>, cache: Handle_2<Self>) -> Handle_2<Self> {
        if cache.has_sufficient_capacity_to_add(1) {
            return cache;
        }
        // Before resizing, delete are any entries whose keys contain cleared weak
        // pointers.
        let range = cache.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                let mut key = TaggedObject::new();
                if !cache.to_key::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, BaseShape<Ptr<HashTableKey>>>(entry, key.p()) {
                    break 'next;
                }
                if cast::<WeakFixedArray, Object, _, Tagged<WeakFixedArray>>(key)
                    .get(ScriptCacheKeyIndex::WeakScript as u32)
                    .is_cleared_weak()
                {
                    // DCHECK(IsUndefined(cache->primary_value_at(entry)));
                    cache.remove_entry(entry);
                }
            }
            begin.inc();
        }
        HashTable::<Self, CompilationCacheShape>::ensure_capacity::<_, 0>(isolate, cache, 1, AllocationType::Young)
    }

    pub unsafe fn put_script(
        mut cache: Handle_2<Self>,
        mut src: Handle_2<String>,
        maybe_wrapped_arguments: MaybeHandle<FixedArray>,
        value: DirectHandle<SharedFunctionInfo>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<Self> {
        src = String::flatten_isolate_string_handle(isolate, src, AllocationType::Young);
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(value.script()), isolate);
        let mut script_name = MaybeHandle::<Object>::new();
        if is_string(script.name()) {
            script_name = MaybeHandle::from_handle_2(handle::<_, Handle<Object>>(script.name(), isolate));
        }
        let host_defined_options = Handle_2::with_object(script.host_defined_options(), isolate);
        rt::local!(
            key = ScriptCacheKey::construct_with_name(
                src,
                script_name,
                script.line_offset(),
                script.column_offset(),
                script.origin_options(),
                MaybeHandle::from_handle(host_defined_options),
                maybe_wrapped_arguments,
                isolate
            )
        );
        let k = key.as_handle(isolate, value);
        // Check whether there is already a matching entry. If so, we must overwrite
        // it. This allows an entry whose value is undefined to upgrade to contain a
        // SharedFunctionInfo.
        let mut entry = cache.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.cast());
        let found_existing = entry.is_found();
        if !found_existing {
            cache = Self::ensure_script_table_capacity(isolate, cache);
            entry = cache.find_insertion_entry::<Isolate, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(isolate, key.hash());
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
        cache.set_key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry, k.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cache.set_primary_value_at(
            entry,
            TaggedObject::from_tagged_impl(value.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if !found_existing {
            cache.element_added();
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
        src = String::flatten_isolate_string_direct_handle(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(src, outer_info, language_mode, position);
        let entry = table.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.p().cast());
        if entry.is_not_found() {
            return;
        }
        if !is_fixed_array(table.key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry)) {
            return;
        }
        let obj = table.primary_value_at(entry);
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
        src = String::flatten_isolate_string_direct_handle(isolate, src, AllocationType::Young);
        let mut key = EvalCacheKey::new(src, outer_info, js_function.shared().language_mode(), position);
        let k = key.as_handle(isolate);
        cache = HashTable::<Self, CompilationCacheShape>::ensure_capacity_direct_handle::<_, 0>(
            isolate,
            cache,
            1,
            AllocationType::Young,
        );
        // If this key was here before, only its hash is left, or a function whose
        // bytecode was flushed.
        let mut entry = cache.find_entry::<Isolate, Ptr<HashTableKey>, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }, { CompilationCacheShape::MATCH_NEEDS_HOLE_CHECK }, CompilationCacheShape, CompilationCacheShape>(isolate, key.p().cast());
        let found_existing = entry.is_found();
        if found_existing {
            EvalCacheKey::set_used_again(k.deref());
        } else {
            entry = cache.find_insertion_entry::<Isolate, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(isolate, key.hash());
        }
        cache.set_key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry, TaggedObject::from_tagged_impl(k.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cache.set_primary_value_at(
            entry,
            TaggedObject::from_tagged_impl(js_function.shared().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cache.set_eval_js_functions_value_at(
            entry,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // AddToFeedbackCellsMap may allocate a new sub-array to live in the
        // entry, but it won't change the cache array. Therefore EntryToIndex
        // and entry remains correct.
        add_to_js_function_map(cache, entry, js_function);
        if !found_existing {
            cache.element_added();
        }
        cache
    }

    pub unsafe fn put_regexp(
        isolate: Ptr<Isolate>,
        mut cache: DirectHandle<Self>,
        src: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        value: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let key = RegExpKey::new(isolate, src, flags);
        cache = HashTable::<Self, CompilationCacheShape>::ensure_capacity_direct_handle::<_, 0>(
            isolate,
            cache,
            1,
            AllocationType::Young,
        );
        let entry = cache.find_insertion_entry::<Isolate, { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(isolate, key.hash());
        // We store the value in the key slot, and compare the search key
        // to the stored value with a custom IsMatch function during lookups.
        cache.set_key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry, TaggedObject::from_tagged_impl(value.wrapper().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        cache.set_primary_value_at(
            entry,
            TaggedObject::from_tagged_impl(value.wrapper().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        cache.element_added();
        cache
    }

    pub unsafe fn remove(&self, value: TaggedObject) {
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let entry = begin.deref();
            if self.primary_value_at(entry).eq(value.base) {
                self.remove_entry(entry);
            }
            begin.inc();
        }
    }

    /// Ages an entry of the eval cache, see above.
    pub unsafe fn age_eval_entry(&self, entry: InternalIndex) {
        let key = self.key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry);
        if HeapObject::is_smi_object(key) {
            // Only the hash of an entry.
            let new_count = Smi::to_int(self.primary_value_at(entry)).wrapping_sub(1);
            if new_count == 0 {
                self.remove_entry(entry);
            } else {
                rt::dcheck!(new_count > 0);
                self.set_primary_value_at(
                    entry,
                    TaggedObject::from_tagged_impl(Smi::from_int(new_count).base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        let info = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(self.primary_value_at(entry));
        if !info.has_bytecode_array() {
            // The bytecode was flushed.
            self.remove_entry(entry);
        } else if !EvalCacheKey::is_used_again(cast::<FixedArray, Object, _, _>(key)) {
            let hash = CompilationCacheShape::hash_for_object(get_read_only_roots(), key);
            self.set_key_at::<{ HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE }, { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX }>(entry, TaggedObject::from_tagged_impl(Smi::from_int(hash as i32).base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.set_primary_value_at(
                entry,
                TaggedObject::from_tagged_impl(Smi::from_int(Self::HASH_GENERATIONS).base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            self.set_eval_js_functions_value_at(
                entry,
                TaggedUnion::from_tagged_read_only(get_read_only_roots().the_hole_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn remove_entry(&self, entry: InternalIndex) {
        let entry_index = HashTable::<Self, CompilationCacheShape>::entry_to_index::<
            { HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<Self, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(entry);
        let the_hole_value = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        for i in 0..HashTable::<Self, CompilationCacheShape>::ENTRY_SIZE {
            self.set_value(entry_index.wrapping_add(i) as u32, the_hole_value, WriteBarrierMode::SKIP_WRITE_BARRIER);
        }
        self.element_removed();
        // This table does not shrink upon deletion. The script cache depends on that
        // fact, because ensure_script_table_capacity calls remove_entry at a time when
        // shrinking the table would be counterproductive.
    }
}
