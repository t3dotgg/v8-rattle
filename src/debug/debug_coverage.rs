// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-coverage.cc, src/debug/debug-coverage.h

use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::algorithm::{__unwrap_iter_impl, sort, sort_with_comp};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{NewWith3T, UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::lib::vector::{VectorJSFunctionHandle, VectorScriptHandle, vector};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImplObject,
};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::globals::{NO_SOURCE_POSITION, RELAXED_STORE};
use crate::src::debug::debug::Debug;
use crate::src::debug::interface_types::CoverageMode;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{HeapObjectIterator, HeapObjectsFiltering};
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_feedback_vector_heap_object, is_js_function_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::{Script, ScriptIterator, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::print_f;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_coverage::{WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::NativeModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlock {
    pub start: i32,
    pub end: i32,
    pub count: u32,
}

impl CoverageBlock {
    #[inline]
    pub unsafe fn with_s(s: i32, e: i32, c: u32) -> Self { Self { start: s, end: e, count: c } }

    #[inline]
    pub unsafe fn new() -> Self { Self::with_s(NO_SOURCE_POSITION, NO_SOURCE_POSITION, 0) }
}

rt::forward!(CoverageBlock as NewWith3T<i32, i32, u32, (), ()>: new(s: i32, e: i32, c: u32) -> Self = Self::with_s);
rt::forward!(CoverageBlock as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFunction {
    pub start: i32,
    pub end: i32,
    pub count: u32,
    pub name: Handle<String>,
    /// Blocks are sorted by start position, from outer to inner blocks.
    pub blocks: vector<CoverageBlock, allocator<CoverageBlock>>,
    pub has_block_coverage: bool,
}

impl CoverageFunction {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            start: (*other).start,
            end: (*other).end,
            count: (*other).count,
            name: (*other).name,
            blocks: vector::<CoverageBlock, allocator<CoverageBlock>>::new_copy(&raw const (*other).blocks),
            has_block_coverage: (*other).has_block_coverage,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            start: (*other).start,
            end: (*other).end,
            count: (*other).count,
            name: (*other).name,
            blocks: vector::<CoverageBlock, allocator<CoverageBlock>>::new_move(&raw mut (*other).blocks),
            has_block_coverage: (*other).has_block_coverage,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CoverageBlock, allocator<CoverageBlock>>::destroy(&raw mut (*this).blocks);
    }
}

rt::forward!(CoverageFunction as NewWithZone<*const CoverageFunction, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(CoverageFunction as NewWithZone<*mut CoverageFunction, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CoverageFunction as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CoverageFunction {
    #[inline]
    pub unsafe fn new(s: i32, e: i32, c: u32, n: Handle<String>) -> Self {
        Self {
            start: s,
            end: e,
            count: c,
            name: n,
            blocks: vector::<CoverageBlock, allocator<CoverageBlock>>::new(),
            has_block_coverage: false,
        }
    }

    #[inline]
    pub unsafe fn has_non_empty_source_range(this: *const Self) -> bool {
        (*this).start < (*this).end && (*this).start >= 0
    }

    #[inline]
    pub unsafe fn has_blocks(this: *const Self) -> bool {
        !vector::<CoverageBlock, allocator<CoverageBlock>>::empty(&raw const (*this).blocks)
    }
}

impl rt::Destroy for CoverageFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageFunction) { CoverageFunction::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageScript {
    pub script: Handle<Script>,
    /// Functions are sorted by start position, from outer to inner function.
    pub functions: vector<CoverageFunction, allocator<CoverageFunction>>,
}

impl CoverageScript {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            script: (*other).script,
            functions: vector::<CoverageFunction, allocator<CoverageFunction>>::new_move(&raw mut (*other).functions),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CoverageFunction, allocator<CoverageFunction>>::destroy_2(&raw mut (*this).functions);
    }
}

rt::forward!(CoverageScript as NewWithZone<*mut CoverageScript, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CoverageScript as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CoverageScript {
    /// Initialize top-level function in case it has been garbage-collected.
    #[inline]
    pub unsafe fn new(s: Handle<Script>) -> Self {
        Self { script: s, functions: vector::<CoverageFunction, allocator<CoverageFunction>>::new() }
    }
}

rt::forward!(CoverageScript as NewWithZone<Handle<Script>, (), false, (), (), false>: new(s: Handle<Script>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage {
    pub base: vector<CoverageScript, allocator<CoverageScript>>,
}

impl Coverage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CoverageScript, allocator<CoverageScript>>::destroy_2(
            this as *mut vector<CoverageScript, allocator<CoverageScript>>,
        );
    }
}

rt::forward!(Coverage as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Coverage {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: vector::<CoverageScript, allocator<CoverageScript>>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedToCounterMap {
    pub base: TemplateHashMapImplObject,
}

impl SharedToCounterMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TemplateHashMapImplObject::construct_with_initial_capacity(
            this as *mut TemplateHashMapImplObject,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(KeyEqualityMatcher<TaggedObject>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemplateHashMapImplObject::destroy(this as *mut TemplateHashMapImplObject);
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, key: Tagged<SharedFunctionInfo>, count: u32) {
        let entry = TemplateHashMapImplObject::lookup_or_insert_with_value_func(
            this as *mut TemplateHashMapImplObject,
            &raw const key,
            Self::hash(key),
            || -> i32 { 0 },
        );
        let old_count = (*entry).value;
        if u32::MAX - count < old_count {
            (*entry).value = u32::MAX;
        } else {
            (*entry).value = old_count.wrapping_add(count);
        }
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, key: Tagged<SharedFunctionInfo>) -> u32 {
        let entry = TemplateHashMapImplObject::lookup_2(
            this as *const TemplateHashMapImplObject,
            &raw const key,
            Self::hash(key),
        );
        if entry.is_null() {
            return 0;
        }
        (*entry).value
    }

    #[inline]
    pub unsafe fn hash(key: Tagged<SharedFunctionInfo>) -> u32 { key.base.base.ptr() as u32 }
}

impl rt::Destroy for SharedToCounterMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedToCounterMap) { SharedToCounterMap::destroy(this) }
}

pub unsafe fn start_position(info: Tagged<SharedFunctionInfo>) -> i32 {
    let mut start = SharedFunctionInfo::function_token_position(info.arrow());
    if start == NO_SOURCE_POSITION {
        start = SharedFunctionInfo::start_position(info.arrow());
    }
    start
}

pub unsafe fn compare_coverage_block(a: CoverageBlock, b: CoverageBlock) -> bool {
    if a.start == b.start {
        return a.end > b.end;
    }
    a.start < b.start
}

pub unsafe fn compare_coverage_block_plain(p0: *const CoverageBlock, p1: *const CoverageBlock) -> bool {
    compare_coverage_block(*p0, *p1)
}

pub unsafe fn sort_block_data(v: *mut vector<CoverageBlock, allocator<CoverageBlock>>) {
    // Sort according to the block nesting structure.
    sort_with_comp::<
        __wrap_iter<*mut CoverageBlock>,
        Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
        *mut CoverageBlock,
        (),
        __unwrap_iter_impl<__wrap_iter<*mut CoverageBlock>>,
    >(
        vector::<CoverageBlock, allocator<CoverageBlock>>::begin_mut(v),
        vector::<CoverageBlock, allocator<CoverageBlock>>::end_mut(v),
        Some(compare_coverage_block_plain),
    );
}

pub unsafe fn get_sorted_block_data(
    ret: *mut vector<CoverageBlock, allocator<CoverageBlock>>,
    isolate: *mut Isolate,
    shared: Tagged<SharedFunctionInfo>,
) {
    let coverage_info =
        cast::<
            TaggedUnion<Union<CoverageInfo, Undefined>>,
            Tagged<CoverageInfo>,
            CoverageInfo,
            Union<CoverageInfo, Undefined>,
        >(DebugInfo::coverage_info(SharedFunctionInfo::get_debug_info(shared.arrow(), isolate).arrow()));
    *ret = vector::<CoverageBlock, allocator<CoverageBlock>>::new();
    let _result = rt::guard(ret);
    if CoverageInfo::slot_count(coverage_info.arrow()) == 0 {
        core::mem::forget(_result);
        return;
    }
    let mut i: i32 = 0;
    while i < CoverageInfo::slot_count(coverage_info.arrow()) {
        let start_pos = CoverageInfo::slots_start_source_position(coverage_info.arrow(), i);
        let until_pos = CoverageInfo::slots_end_source_position(coverage_info.arrow(), i);
        let count = CoverageInfo::slots_block_count(coverage_info.arrow(), i);
        vector::<CoverageBlock, allocator<CoverageBlock>>::emplace_back_6::<
            i32,
            i32,
            i32,
            *const i32,
            *const i32,
            *const i32,
        >(ret, start_pos, until_pos, count);
        i += 1;
    }
    sort_block_data(ret);
    core::mem::forget(_result);
}

/// A utility class to simplify logic for performing passes over block coverage
/// ranges. Provides access to the implicit tree structure of ranges (i.e. access
/// to parent and sibling blocks), and supports efficient in-place editing and
/// deletion. The underlying backing store is the array of CoverageBlocks stored
/// on the CoverageFunction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlockIterator {
    pub function: *mut CoverageFunction,
    pub nesting_stack: vector<CoverageBlock, allocator<CoverageBlock>>,
    pub ended: bool,
    pub delete_current: bool,
    pub read_index: i32,
    pub write_index: i32,
}

impl CoverageBlockIterator {
    #[inline]
    pub unsafe fn new(function: *mut CoverageFunction) -> Self {
        Self {
            function,
            nesting_stack: vector::<CoverageBlock, allocator<CoverageBlock>>::new(),
            ended: false,
            delete_current: false,
            read_index: -1,
            write_index: -1,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::finalize(this);
        vector::<CoverageBlock, allocator<CoverageBlock>>::destroy(&raw mut (*this).nesting_stack);
    }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool {
        (*this).read_index.wrapping_add(1)
            < vector::<CoverageBlock, allocator<CoverageBlock>>::size(&raw const (*(*this).function).blocks) as i32
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> bool {
        if !Self::has_next(this) {
            if !(*this).ended {
                Self::maybe_write_current(this);
            }
            (*this).ended = true;
            return false;
        }
        // If a block has been deleted, subsequent iteration moves trailing blocks
        // to their updated position within the array.
        Self::maybe_write_current(this);
        if (*this).read_index == -1 {
            // Initialize the nesting stack with the function range.
            vector::<CoverageBlock, allocator<CoverageBlock>>::emplace_back_5::<i32, i32, u32>(
                &raw mut (*this).nesting_stack,
                (*(*this).function).start,
                (*(*this).function).end,
                (*(*this).function).count,
            );
        } else if !(*this).delete_current {
            vector::<CoverageBlock, allocator<CoverageBlock>>::emplace_back_13(
                &raw mut (*this).nesting_stack,
                *Self::get_block(this),
            );
        }
        (*this).delete_current = false;
        (*this).read_index = (*this).read_index.wrapping_add(1);
        let block = Self::get_block(this);
        while vector::<CoverageBlock, allocator<CoverageBlock>>::size(&raw const (*this).nesting_stack) > 1
            && (*vector::<CoverageBlock, allocator<CoverageBlock>>::back_mut(&raw mut (*this).nesting_stack)).end
                <= (*block).start
        {
            vector::<CoverageBlock, allocator<CoverageBlock>>::pop_back(&raw mut (*this).nesting_stack);
        }
        true
    }

    #[inline]
    pub unsafe fn get_block(this: *mut Self) -> *mut CoverageBlock {
        vector::<CoverageBlock, allocator<CoverageBlock>>::index_mut(
            &raw mut (*(*this).function).blocks,
            (*this).read_index as usize,
        )
    }

    #[inline]
    pub unsafe fn get_next_block(this: *mut Self) -> *mut CoverageBlock {
        vector::<CoverageBlock, allocator<CoverageBlock>>::index_mut(
            &raw mut (*(*this).function).blocks,
            (*this).read_index.wrapping_add(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn get_previous_block(this: *mut Self) -> *mut CoverageBlock {
        vector::<CoverageBlock, allocator<CoverageBlock>>::index_mut(
            &raw mut (*(*this).function).blocks,
            (*this).read_index.wrapping_sub(1) as usize,
        )
    }

    #[inline]
    pub unsafe fn get_parent(this: *mut Self) -> *mut CoverageBlock {
        vector::<CoverageBlock, allocator<CoverageBlock>>::back_mut(&raw mut (*this).nesting_stack)
    }

    #[inline]
    pub unsafe fn has_sibling_or_child(this: *mut Self) -> bool {
        Self::has_next(this) && (*Self::get_next_block(this)).start < (*Self::get_parent(this)).end
    }

    #[inline]
    pub unsafe fn get_sibling_or_child(this: *mut Self) -> *mut CoverageBlock { Self::get_next_block(this) }

    /// A range is considered to be at top level if its parent range is the
    /// function range.
    #[inline]
    pub unsafe fn is_top_level(this: *const Self) -> bool {
        vector::<CoverageBlock, allocator<CoverageBlock>>::size(&raw const (*this).nesting_stack) == 1
    }

    #[inline]
    pub unsafe fn delete_block(this: *mut Self) { (*this).delete_current = true; }

    #[inline]
    pub unsafe fn maybe_write_current(this: *mut Self) {
        if (*this).delete_current {
            return;
        }
        if (*this).read_index >= 0 && (*this).write_index != (*this).read_index {
            *vector::<CoverageBlock, allocator<CoverageBlock>>::index_mut(
                &raw mut (*(*this).function).blocks,
                (*this).write_index as usize,
            ) = *vector::<CoverageBlock, allocator<CoverageBlock>>::index_mut(
                &raw mut (*(*this).function).blocks,
                (*this).read_index as usize,
            );
        }
        (*this).write_index = (*this).write_index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize(this: *mut Self) {
        while Self::next(this) {
            // Just iterate to the end.
        }
        vector::<CoverageBlock, allocator<CoverageBlock>>::resize(
            &raw mut (*(*this).function).blocks,
            (*this).write_index as usize,
        );
    }
}

impl rt::Destroy for CoverageBlockIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageBlockIterator) { CoverageBlockIterator::destroy(this) }
}

pub unsafe fn have_same_source_range(lhs: CoverageBlock, rhs: CoverageBlock) -> bool {
    lhs.start == rhs.start && lhs.end == rhs.end
}

pub unsafe fn merge_duplicate_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) && CoverageBlockIterator::has_next(&raw const iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        let next_block = CoverageBlockIterator::get_next_block(&raw mut iter);
        if !have_same_source_range(*block, *next_block) {
            continue;
        }
        (*next_block).count = (*block).count.max((*next_block).count);
        CoverageBlockIterator::delete_block(&raw mut iter);
    }
}

/// Rewrite position singletons (produced by unconditional control flow
/// like return statements, and by continuation counters) into source
/// ranges that end at the next sibling range or the end of the parent
/// range, whichever comes first.
pub unsafe fn rewrite_position_singletons_to_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        let parent = CoverageBlockIterator::get_parent(&raw mut iter);
        if (*block).start >= (*function).end {
            CoverageBlockIterator::delete_block(&raw mut iter);
        } else if (*block).end == NO_SOURCE_POSITION {
            // The current block ends at the next sibling block (if it exists) or the
            // end of the parent block otherwise.
            if CoverageBlockIterator::has_sibling_or_child(&raw mut iter) {
                (*block).end = (*CoverageBlockIterator::get_sibling_or_child(&raw mut iter)).start;
            } else if CoverageBlockIterator::is_top_level(&raw const iter) {
                // See https://crbug.com/v8/6661. Functions are special-cased because
                // we never want the closing brace to be uncovered. This is mainly to
                // avoid a noisy UI.
                (*block).end = (*parent).end.wrapping_sub(1);
            } else {
                (*block).end = (*parent).end;
            }
        }
    }
}

pub unsafe fn merge_consecutive_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        if CoverageBlockIterator::has_sibling_or_child(&raw mut iter) {
            let sibling = CoverageBlockIterator::get_sibling_or_child(&raw mut iter);
            if (*sibling).start == (*block).end && (*sibling).count == (*block).count {
                // Best-effort: this pass may miss mergeable siblings in the presence of
                // child blocks.
                (*sibling).start = (*block).start;
                CoverageBlockIterator::delete_block(&raw mut iter);
            }
        }
    }
}

pub unsafe fn merge_nested_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        let parent = CoverageBlockIterator::get_parent(&raw mut iter);
        if (*parent).count == (*block).count {
            // Transformation may not be valid if sibling blocks exist with a
            // differing count.
            CoverageBlockIterator::delete_block(&raw mut iter);
        }
    }
}

pub unsafe fn rewrite_function_scope_counter(function: *mut CoverageFunction) {
    // Every function must have at least the top-level function counter.
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    if CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        if (*block).start == SourceRange::FUNCTION_LITERAL_SOURCE_POSITION
            && (*block).end == SourceRange::FUNCTION_LITERAL_SOURCE_POSITION
        {
            // If a function-scope block exists, overwrite the function count. It has
            // a more reliable count than what we get from the FeedbackVector (which
            // is imprecise e.g. for generator functions and optimized code).
            (*function).count = (*block).count;
            // Then delete it; for compatibility with non-block coverage modes, the
            // function-scope block is expected in CoverageFunction, not as a
            // CoverageBlock.
            CoverageBlockIterator::delete_block(&raw mut iter);
        }
    }
}

pub unsafe fn filter_aliased_singletons(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    CoverageBlockIterator::next(&raw mut iter); // Advance once since we reference the previous block later.
    while CoverageBlockIterator::next(&raw mut iter) {
        let previous_block = CoverageBlockIterator::get_previous_block(&raw mut iter);
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        let is_singleton = (*block).end == NO_SOURCE_POSITION;
        let aliases_start = (*block).start == (*previous_block).start;
        if is_singleton && aliases_start {
            // The previous block must have a full range since duplicate singletons
            // have already been merged.
            // Likewise, the next block must have another start position since
            // singletons are sorted to the end.
            CoverageBlockIterator::delete_block(&raw mut iter);
        }
    }
}

pub unsafe fn filter_uncovered_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        let parent = CoverageBlockIterator::get_parent(&raw mut iter);
        if (*block).count == 0 && (*parent).count == 0 {
            CoverageBlockIterator::delete_block(&raw mut iter);
        }
    }
}

pub unsafe fn filter_empty_ranges(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        if (*block).start == (*block).end {
            CoverageBlockIterator::delete_block(&raw mut iter);
        }
    }
}

pub unsafe fn clamp_to_binary(function: *mut CoverageFunction) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while CoverageBlockIterator::next(&raw mut iter) {
        let block = CoverageBlockIterator::get_block(&raw mut iter);
        if (*block).count > 0 {
            (*block).count = 1;
        }
    }
}

pub unsafe fn reset_all_block_counts(isolate: *mut Isolate, shared: Tagged<SharedFunctionInfo>) {
    let coverage_info =
        cast::<
            TaggedUnion<Union<CoverageInfo, Undefined>>,
            Tagged<CoverageInfo>,
            CoverageInfo,
            Union<CoverageInfo, Undefined>,
        >(DebugInfo::coverage_info(SharedFunctionInfo::get_debug_info(shared.arrow(), isolate).arrow()));
    let mut i: i32 = 0;
    while i < CoverageInfo::slot_count(coverage_info.arrow()) {
        CoverageInfo::reset_block_count(coverage_info.arrow(), i);
        i += 1;
    }
}

pub unsafe fn is_block_mode(mode: CoverageMode) -> bool {
    match mode {
        CoverageMode::BlockBinary | CoverageMode::BlockCount => true,
        _ => false,
    }
}

pub unsafe fn is_binary_mode(mode: CoverageMode) -> bool {
    match mode {
        CoverageMode::BlockBinary | CoverageMode::PreciseBinary => true,
        _ => false,
    }
}

pub unsafe fn collect_block_coverage_internal(
    isolate: *mut Isolate,
    function: *mut CoverageFunction,
    info: Tagged<SharedFunctionInfo>,
    mode: CoverageMode,
) {
    // Functions with empty source ranges are not interesting to report. This can
    // happen e.g. for internally-generated functions like class constructors.
    if !CoverageFunction::has_non_empty_source_range(function) {
        return;
    }
    (*function).has_block_coverage = true;
    {
        rt::temp!(t, vector<CoverageBlock, allocator<CoverageBlock>>);
        get_sorted_block_data(t.p(), isolate, info);
        vector::<CoverageBlock, allocator<CoverageBlock>>::assign_move(&raw mut (*function).blocks, t.live());
    }
    // If in binary mode, only report counts of 0/1.
    if matches!(mode, CoverageMode::BlockBinary) {
        clamp_to_binary(function);
    }
    // To stay compatible with non-block coverage modes, the function-scope count
    // is expected to be in the CoverageFunction, not as part of its blocks.
    // This finds the function-scope counter, overwrites CoverageFunction::count,
    // and removes it from the block list.
    //
    // Important: Must be called before other transformation passes.
    rewrite_function_scope_counter(function);
    // Functions without blocks don't need to be processed further.
    if !CoverageFunction::has_blocks(function) {
        return;
    }
    // Remove singleton ranges with the same start position as a full range and
    // throw away their counts.
    // Singleton ranges are only intended to split existing full ranges and should
    // never expand into a full range. Consider 'if (cond) { ... } else { ... }'
    // as a problematic example; if the then-block produces a continuation
    // singleton, it would incorrectly expand into the else range.
    // For more context, see https://crbug.com/v8/8237.
    filter_aliased_singletons(function);
    // Rewrite all singletons (created e.g. by continuations and unconditional
    // control flow) to ranges.
    rewrite_position_singletons_to_ranges(function);
    // Merge nested and consecutive ranges with identical counts.
    // Note that it's necessary to merge duplicate ranges prior to merging nested
    // changes in order to avoid invalid transformations. See crbug.com/827530.
    merge_consecutive_ranges(function);
    sort_block_data(&raw mut (*function).blocks);
    merge_duplicate_ranges(function);
    merge_nested_ranges(function);
    merge_consecutive_ranges(function);
    // Filter out ranges with count == 0 unless the immediate parent range has
    // a count != 0.
    filter_uncovered_ranges(function);
    // Filter out ranges of zero length.
    filter_empty_ranges(function);
}

pub unsafe fn collect_block_coverage(
    isolate: *mut Isolate,
    function: *mut CoverageFunction,
    info: Tagged<SharedFunctionInfo>,
    mode: CoverageMode,
) {
    collect_block_coverage_internal(isolate, function, info, mode);
    // Reset all counters on the DebugInfo to zero.
    reset_all_block_counts(isolate, info);
}

pub unsafe fn print_block_coverage(
    function: *const CoverageFunction,
    info: Tagged<SharedFunctionInfo>,
    has_nonempty_source_range: bool,
    function_is_relevant: bool,
) {
    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, function_name = String::to_c_string((*function).name.arrow().arrow(), std::ptr::null_mut::<usize>()));
    print_f(
        c"Coverage for function='%s', SFI=%p, has_nonempty_source_range=%d, function_is_relevant=%d\n".as_ptr(),
        rt::va!(
            function_name.get(),
            info.base.base.ptr() as *mut rt::c_void,
            has_nonempty_source_range as i32,
            function_is_relevant as i32
        ),
    );
    print_f(
        c"{start: %d, end: %d, count: %d}\n".as_ptr(),
        rt::va!((*function).start, (*function).end, (*function).count),
    );
    for block in rt::each(
        vector::<CoverageBlock, allocator<CoverageBlock>>::begin(&raw const (*function).blocks).__i,
        vector::<CoverageBlock, allocator<CoverageBlock>>::end(&raw const (*function).blocks).__i,
    ) {
        print_f(c"{start: %d, end: %d, count: %d}\n".as_ptr(), rt::va!((*block).start, (*block).end, (*block).count));
    }
}

pub unsafe fn collect_and_maybe_reset_counts(
    isolate: *mut Isolate,
    counter_map: *mut SharedToCounterMap,
    coverage_mode: CoverageMode,
) {
    let reset_count = !matches!(coverage_mode, CoverageMode::BestEffort);
    match Isolate::code_coverage_mode(isolate) {
        CoverageMode::BlockBinary
        | CoverageMode::BlockCount
        | CoverageMode::PreciseBinary
        | CoverageMode::PreciseCount => {
            // Feedback vectors are already listed to prevent losing them to GC.
            let list = cast::<Handle<Object>, Handle<ArrayList>, ArrayList, Object>(
                Factory::feedback_vectors_for_profiling_tools(Isolate::factory(isolate)),
            );
            let list_len = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow()));
            for i in 0..list_len {
                let vector = cast::<TaggedObject, Tagged<FeedbackVector>, FeedbackVector, Object>(TaggedArrayBase::<
                    ArrayList,
                    Object,
                    HeapObject,
                >::get(
                    list.arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    i,
                ));
                let shared = FeedbackVector::shared_function_info(vector.arrow());
                let mut count = FeedbackVector::invocation_count(vector.arrow()) as u32;
                if reset_count {
                    FeedbackVector::clear_invocation_count(vector.arrow(), RELAXED_STORE);
                }
                SharedToCounterMap::add(counter_map, shared, count);
            }
        }
        CoverageMode::BestEffort => {
            rt::object!(
                heap_iterator =
                    HeapObjectIterator::construct(Isolate::heap_mut(isolate), HeapObjectsFiltering::NoFiltering)
            );
            let mut current_obj = HeapObjectIterator::next(heap_iterator);
            while !current_obj.is_null() {
                'next: {
                    if !is_js_function_heap_object(current_obj) {
                        break 'next;
                    }
                    let func = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(current_obj);
                    let shared = JSFunction::shared(func.arrow());
                    if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow()) {
                        break 'next;
                    }
                    if !(JSFunction::has_feedback_vector(func.arrow())
                        || JSFunction::has_closure_feedback_cell_array(func.arrow()))
                    {
                        break 'next;
                    }
                    let mut count: u32 = 0;
                    if JSFunction::has_feedback_vector(func.arrow()) {
                        count =
                            FeedbackVector::invocation_count(JSFunction::feedback_vector(func.arrow()).arrow()) as u32;
                    } else if SharedFunctionInfo::has_bytecode_array(JSFunction::shared(func.arrow()).arrow())
                        && FeedbackCell::interrupt_budget(JSFunction::raw_feedback_cell(func.arrow()).arrow())
                            < TieringManager::interrupt_budget_for(isolate, func, optional::<CodeKind>::new_code_kind())
                    {
                        // We haven't allocated feedback vector, but executed the function
                        // atleast once. We don't have precise invocation count here.
                        count = 1;
                    }
                    SharedToCounterMap::add(counter_map, shared, count);
                }
                current_obj = HeapObjectIterator::next(heap_iterator);
            }
            // Also check functions on the stack to collect the count map. With lazy
            // feedback allocation we may miss counting functions if the feedback
            // vector wasn't allocated yet and the function's interrupt budget wasn't
            // updated (i.e. it didn't execute return / jump).
            {
                rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
                while !JavaScriptStackFrameIterator::done(it) {
                    'next: {
                        let shared = JSFunction::shared(
                            JavaScriptFrame::function(JavaScriptStackFrameIterator::frame(it)).arrow(),
                        );
                        if SharedToCounterMap::get(counter_map, shared) != 0 {
                            break 'next;
                        }
                        SharedToCounterMap::add(counter_map, shared, 1);
                    }
                    JavaScriptStackFrameIterator::advance(it);
                }
            }
        }
    }
}

/// A {SFI, count} tuple is used to sort by source range (stored on
/// the SFI) and call count (in the counter map).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoAndCount {
    pub info: Handle<SharedFunctionInfo>,
    pub count: u32,
    pub start: i32,
    pub end: i32,
}

impl SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).info = (*other).info;
        (*this).count = (*other).count;
        (*this).start = (*other).start;
        (*this).end = (*other).end;
        this
    }
}

rt::forward!(SharedFunctionInfoAndCount as AssignMove<*mut SharedFunctionInfoAndCount, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn new(info: Handle<SharedFunctionInfo>, count: u32) -> Self {
        Self {
            info,
            count,
            start: start_position(info.deref()),
            end: SharedFunctionInfo::end_position(info.arrow().arrow()),
        }
    }

    /// Sort by:
    /// - start, ascending.
    /// - end, descending.
    /// - info.is_toplevel() first
    /// - count, descending.
    #[inline]
    pub unsafe fn lt(this: *const Self, that: *const Self) -> bool {
        if (*this).start != (*that).start {
            return (*this).start < (*that).start;
        }
        if (*this).end != (*that).end {
            return (*this).end > (*that).end;
        }
        if SharedFunctionInfo::is_toplevel((*this).info.arrow().arrow())
            != SharedFunctionInfo::is_toplevel((*that).info.arrow().arrow())
        {
            return SharedFunctionInfo::is_toplevel((*this).info.arrow().arrow());
        }
        (*this).count > (*that).count
    }
}

rt::forward!(SharedFunctionInfoAndCount as handles::New<Handle<SharedFunctionInfo>, u32>: new(info: Handle<SharedFunctionInfo>, count: u32) -> Self = Self::new);

impl Coverage {
    /// Collecting precise coverage only works if the modes PreciseCount or
    /// PreciseBinary is selected. The invocation count is reset on collection.
    /// In case of PreciseCount, an updated count since last collection is
    /// returned. In case of PreciseBinary, a count of 1 is returned if a
    /// function has been executed for the first time since last collection.
    pub unsafe fn collect_precise(isolate: *mut Isolate) -> unique_ptr<Self, default_delete<Self>> {
        let mut result = Self::collect(isolate, Isolate::code_coverage_mode(isolate));
        let _result = rt::guard(&raw mut result);
        if Isolate::is_precise_binary_code_coverage(isolate) || Isolate::is_block_binary_code_coverage(isolate) {
            // We do not have to hold onto feedback vectors for invocations we already
            // reported. So we can reset the list.
            Isolate::set_feedback_vectors_for_profiling_tools(
                isolate,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).empty_array_list().base.base.base),
            );
        }
        core::mem::forget(_result);
        result
    }

    /// Collecting best effort coverage always works, but may be imprecise
    /// depending on selected mode. The invocation count is not reset.
    pub unsafe fn collect_best_effort(isolate: *mut Isolate) -> unique_ptr<Self, default_delete<Self>> {
        Self::collect(isolate, CoverageMode::BestEffort)
    }

    pub unsafe fn collect_wasm_data(isolate: *mut Isolate) -> unique_ptr<Self, default_delete<Self>> {
        // Unsupported if jitless mode is enabled at build-time since related
        // optimizations deactivate invocation count updates.
        check!(!false, c"!V8_JITLESS_BOOL");
        // Iterate shared function infos of every script and build a mapping
        // between source ranges and invocation counts.
        let mut result = unique_ptr::<Self, default_delete<Self>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(),
        ));
        let _result = rt::guard(&raw mut result);
        // We cannot allocate inside the iterator, so we temporarily store function
        // names as std::strings in this vector.
        rt::scoped!(vector<string, allocator<string>>, function_names = vector::<string, allocator<string>>::new());
        {
            rt::local!(script_it = ScriptIterator::construct(isolate));
            let mut script = ScriptIterator::next(script_it);
            while !script.base.is_null() {
                'next: {
                    if !matches!(Script::type_(script.arrow()), ScriptType::Wasm) {
                        break 'next;
                    }
                    // Create and add new script data.
                    vector::<CoverageScript, allocator<CoverageScript>>::emplace_back_15::<
                        Handle<Script>,
                        Handle<Script>,
                    >(
                        result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>,
                        &mut handle::<Tagged<Script>, Script>(script, isolate),
                    );
                    let functions = &raw mut (*vector::<CoverageScript, allocator<CoverageScript>>::back_mut(
                        result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>,
                    ))
                    .functions;
                    rt::scoped!(
                        CppGCManagedPtr<NativeModule>,
                        native_module = Script::wasm_native_module(script.arrow())
                    );
                    let wasm_module =
                        NativeModule::module(CppGCManagedPtr::<NativeModule>::arrow_mut(&raw mut native_module));
                    let coverage_data = (*NativeModule::coverage_data(CppGCManagedPtr::<NativeModule>::arrow_mut(
                        &raw mut native_module,
                    )))
                    .get() as *const WasmModuleCoverageData;
                    let mut declared_function_index: i32 = 0;
                    while declared_function_index < WasmModuleCoverageData::function_count(coverage_data) as i32 {
                        {
                            let function_index =
                                declared_function_index.wrapping_add((*wasm_module).num_imported_functions as i32);
                            rt::object!(sb = StringBuilder::construct());
                            rt::object!(
                                names_provider = NamesProvider::construct(
                                    wasm_module,
                                    NativeModule::wire_bytes(CppGCManagedPtr::<NativeModule>::arrow_mut(
                                        &raw mut native_module
                                    ))
                                )
                            );
                            NamesProvider::print_function_name(
                                names_provider,
                                sb,
                                function_index as u32,
                                FunctionNamesBehavior::DevTools,
                                IndexAsComment::DontPrintIndex,
                            );
                            vector::<string, allocator<string>>::emplace_back_9::<*const i8, usize, *const i8, usize>(
                                &raw mut function_names,
                                &mut StringBuilder::start(sb),
                                &mut StringBuilder::length(sb),
                            );
                            rt::scoped!(
                                CoverageFunction,
                                function = CoverageFunction::new(
                                    0,
                                    0,
                                    0,
                                    Handle::<String>::from_handle::<InternalizedString>(
                                        FactoryBase::<Factory>::empty_string(
                                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                        )
                                    )
                                )
                            );
                            let function_coverage = WasmModuleCoverageData::get_function_coverage_data(
                                coverage_data,
                                declared_function_index as usize,
                            ) as *const WasmFunctionCoverageData;
                            if !function_coverage.is_null() {
                                let code_ranges = WasmFunctionCoverageData::code_ranges(function_coverage);
                                for i_code_range in 0..code_ranges.size() {
                                    let code_range = *code_ranges.index(i_code_range);
                                    let counters = WasmFunctionCoverageData::counters(function_coverage);
                                    vector::<CoverageBlock, allocator<CoverageBlock>>::emplace_back_5::<i32, i32, u32>(
                                        &raw mut function.blocks,
                                        code_range.start,
                                        code_range.end,
                                        *counters.index(i_code_range),
                                    );
                                }
                            }
                            vector::<CoverageFunction, allocator<CoverageFunction>>::emplace_back_coverage_function(
                                functions,
                                &raw mut function,
                            );
                        }
                        declared_function_index += 1;
                    }
                    // Remove entries for scripts that have no coverage.
                    if vector::<CoverageFunction, allocator<CoverageFunction>>::empty(functions) {
                        vector::<CoverageScript, allocator<CoverageScript>>::pop_back_2(
                            result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>
                        );
                    }
                }
                script = ScriptIterator::next(script_it);
            }
        }
        let mut i_name: usize = 0;
        let range = result.deref();
        for script in rt::each(
            vector::<CoverageScript, allocator<CoverageScript>>::begin_mut(
                range as *mut vector<CoverageScript, allocator<CoverageScript>>,
            )
            .__i,
            vector::<CoverageScript, allocator<CoverageScript>>::end_mut(
                range as *mut vector<CoverageScript, allocator<CoverageScript>>,
            )
            .__i,
        ) {
            for function in rt::each(
                vector::<CoverageFunction, allocator<CoverageFunction>>::begin_mut(&raw mut (*script).functions).__i,
                vector::<CoverageFunction, allocator<CoverageFunction>>::end_mut(&raw mut (*script).functions).__i,
            ) {
                (*function).name = Factory::internalize_utf8_string(
                    Isolate::factory(isolate),
                    string::to_string_view(vector::<string, allocator<string>>::index_mut(
                        &raw mut function_names,
                        i_name,
                    )),
                );
                i_name = i_name.wrapping_add(1);
            }
        }
        core::mem::forget(_result);
        result
    }

    pub unsafe fn collect(
        isolate: *mut Isolate,
        collection_mode: CoverageMode,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Unsupported if jitless mode is enabled at build-time since related
        // optimizations deactivate invocation count updates.
        check!(!false, c"!V8_JITLESS_BOOL");
        // Collect call counts for all functions.
        rt::object!(counter_map = SharedToCounterMap::construct());
        collect_and_maybe_reset_counts(isolate, counter_map, collection_mode);
        // Iterate shared function infos of every script and build a mapping
        // between source ranges and invocation counts.
        let mut result = unique_ptr::<Self, default_delete<Self>>::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(),
        ));
        let _result = rt::guard(&raw mut result);
        rt::scoped!(VectorScriptHandle, scripts = VectorScriptHandle::new());
        rt::local!(script_it = ScriptIterator::construct(isolate));
        let mut script = ScriptIterator::next(script_it);
        while !script.base.is_null() {
            if Script::is_user_java_script(script.arrow()) {
                VectorScriptHandle::push_back_move(&raw mut scripts, handle::<Tagged<Script>, Script>(script, isolate));
            }
            script = ScriptIterator::next(script_it);
        }
        for mut script in rt::values(
            VectorScriptHandle::begin_mut(&raw mut scripts).__i,
            VectorScriptHandle::end_mut(&raw mut scripts).__i,
        ) {
            // Create and add new script data.
            vector::<CoverageScript, allocator<CoverageScript>>::emplace_back_15::<Handle<Script>, *mut Handle<Script>>(
                result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>,
                &raw mut script,
            );
            let functions = &raw mut (*vector::<CoverageScript, allocator<CoverageScript>>::back_mut(
                result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>
            ))
            .functions;
            rt::scoped!(vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>, sorted = vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::new());
            {
                // Sort functions by start position, from outer to inner functions.
                rt::local!(infos = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
                let mut info = SharedFunctionInfoScriptIterator::next(infos);
                while !info.base.is_null() {
                    vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::emplace_back::<
                        Handle<SharedFunctionInfo>,
                        u32,
                        Handle<SharedFunctionInfo>,
                        u32,
                    >(
                        &raw mut sorted,
                        handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(info, isolate),
                        SharedToCounterMap::get(counter_map, info),
                    );
                    info = SharedFunctionInfoScriptIterator::next(infos);
                }
                sort::<
                    __wrap_iter<*mut SharedFunctionInfoAndCount>,
                    *mut SharedFunctionInfoAndCount,
                    __unwrap_iter_impl<__wrap_iter<*mut SharedFunctionInfoAndCount>>,
                >(
                    vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::begin_mut(
                        &raw mut sorted,
                    ),
                    vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::end_mut(
                        &raw mut sorted,
                    ),
                );
            }
            // Stack to track nested functions, referring function by index.
            rt::scoped!(vector<usize, allocator<usize>>, nesting = vector::<usize, allocator<usize>>::new());
            // Use sorted list to reconstruct function nesting.
            for v in rt::each(
                vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::begin_mut(&raw mut sorted)
                    .__i,
                vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::end_mut(&raw mut sorted)
                    .__i,
            ) {
                let mut info = DirectHandle::<SharedFunctionInfo>::from_handle((*v).info);
                let start = (*v).start;
                let end = (*v).end;
                let mut count = (*v).count;
                // Find the correct outer function based on start position.
                //
                // This is, in general, not robust when considering two functions with
                // identical source ranges; then the notion of inner and outer is unclear.
                // Identical source ranges arise when the source range of top-most entity
                // (e.g. function) in the script is identical to the whole script, e.g.
                // <script>function foo() {}<script>. The script has its own shared
                // function info, which has the same source range as the SFI for `foo`.
                // Node.js creates an additional wrapper for scripts (again with identical
                // source range) and those wrappers will have a call count of zero even if
                // the wrapped script was executed (see v8:9212). We mitigate this issue
                // by sorting top-level SFIs first among SFIs with the same source range:
                // This ensures top-level SFIs are processed first. If a top-level SFI has
                // a non-zero call count, it gets recorded due to `function_is_relevant`
                // below (e.g. script wrappers), while top-level SFIs with zero call count
                // do not get reported (this ensures node's extra wrappers do not get
                // reported). If two SFIs with identical source ranges get reported, we
                // report them in decreasing order of call count, as in all known cases
                // this corresponds to the nesting order. In the case of the script tag
                // example above, we report the zero call count of `foo` last. As it turns
                // out, embedders started to rely on functions being reported in nesting
                // order.
                // TODO(jgruber):  Investigate whether it is possible to remove node's
                // extra  top-level wrapper script, or change its source range, or ensure
                // that it follows the invariant that nesting order is descending count
                // order for SFIs with identical source ranges.
                while !vector::<usize, allocator<usize>>::empty(&raw const nesting)
                    && (*vector::<CoverageFunction, allocator<CoverageFunction>>::at_mut(
                        functions,
                        *vector::<usize, allocator<usize>>::back_mut(&raw mut nesting),
                    ))
                    .end <= start
                {
                    vector::<usize, allocator<usize>>::pop_back(&raw mut nesting);
                }
                if count != 0 {
                    match collection_mode {
                        CoverageMode::BlockCount | CoverageMode::PreciseCount => {}
                        CoverageMode::BlockBinary | CoverageMode::PreciseBinary => {
                            count = if SharedFunctionInfo::has_reported_binary_coverage(info.arrow().arrow().arrow()) {
                                0i32
                            } else {
                                1i32
                            } as u32;
                            SharedFunctionInfo::set_has_reported_binary_coverage(info.arrow().arrow().arrow(), true);
                        }
                        CoverageMode::BestEffort => {
                            count = 1;
                        }
                    }
                }
                let name = SharedFunctionInfo::debug_name(isolate, info, AllowAllocation::new(true));
                rt::scoped!(CoverageFunction, function = CoverageFunction::new(start, end, count, name));
                if is_block_mode(collection_mode)
                    && SharedFunctionInfo::has_coverage_info(info.arrow().arrow().arrow(), isolate)
                {
                    collect_block_coverage(isolate, &raw mut function, info.deref(), collection_mode);
                }
                // Only include a function range if itself or its parent function is
                // covered, or if it contains non-trivial block coverage.
                let is_covered = count != 0;
                let parent_is_covered = !vector::<usize, allocator<usize>>::empty(&raw const nesting)
                    && (*vector::<CoverageFunction, allocator<CoverageFunction>>::at_mut(
                        functions,
                        *vector::<usize, allocator<usize>>::back_mut(&raw mut nesting),
                    ))
                    .count
                        != 0;
                let has_block_coverage =
                    !vector::<CoverageBlock, allocator<CoverageBlock>>::empty(&raw const function.blocks);
                let function_is_relevant = is_covered || parent_is_covered || has_block_coverage;
                // It must also have a non-empty source range (otherwise it is not
                // interesting to report).
                let has_nonempty_source_range = CoverageFunction::has_non_empty_source_range(&raw const function);
                if has_nonempty_source_range && function_is_relevant {
                    vector::<usize, allocator<usize>>::push_back_usize(
                        &raw mut nesting,
                        vector::<CoverageFunction, allocator<CoverageFunction>>::size(functions),
                    );
                    vector::<CoverageFunction, allocator<CoverageFunction>>::emplace_back_coverage_function(
                        functions,
                        &raw mut function,
                    );
                }
                if V8_FLAGS.trace_block_coverage.to_bool() {
                    print_block_coverage(
                        &raw const function,
                        info.deref(),
                        has_nonempty_source_range,
                        function_is_relevant,
                    );
                }
            }
            // Remove entries for scripts that have no coverage.
            if vector::<CoverageFunction, allocator<CoverageFunction>>::empty(functions) {
                vector::<CoverageScript, allocator<CoverageScript>>::pop_back_2(
                    result.arrow() as *mut vector<CoverageScript, allocator<CoverageScript>>
                );
            }
        }
        core::mem::forget(_result);
        result
    }

    pub unsafe fn select_mode(isolate: *mut Isolate, mode: CoverageMode) {
        if mode != Isolate::code_coverage_mode(isolate) {
            // Changing the coverage mode can change the bytecode that would be
            // generated for a function, which can interfere with lazy source positions,
            // so just force source position collection whenever there's such a change.
            Isolate::collect_source_positions_for_all_bytecode_arrays(isolate);
            // Changing the coverage mode changes the generated bytecode and hence it is
            // not safe to flush bytecode. Set a flag here, so we can disable bytecode
            // flushing.
            Isolate::set_disable_bytecode_flushing(isolate, true);
        }
        match mode {
            CoverageMode::BestEffort => {
                // Note that DevTools switches back to best-effort coverage once the
                // recording is stopped. Since we delete coverage infos at that point, any
                // following coverage recording (without reloads) will be at function
                // granularity.
                Debug::remove_all_coverage_infos(Isolate::debug(isolate));
                Isolate::set_feedback_vectors_for_profiling_tools(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    ),
                );
            }
            CoverageMode::BlockBinary
            | CoverageMode::BlockCount
            | CoverageMode::PreciseBinary
            | CoverageMode::PreciseCount => {
                let _scope = rt::scoped(HandleScope::new(isolate));
                // Remove all optimized function. Optimized and inlined functions do not
                // increment invocation count.
                Deoptimizer::deoptimize_all(isolate);
                rt::scoped!(VectorJSFunctionHandle, funcs_needing_feedback_vector = VectorJSFunctionHandle::new());
                {
                    rt::object!(
                        heap_iterator = HeapObjectIterator::construct(
                            Isolate::heap_mut(isolate),
                            HeapObjectsFiltering::NoFiltering
                        )
                    );
                    let mut o = HeapObjectIterator::next(heap_iterator);
                    while !o.is_null() {
                        if is_js_function_heap_object(o) {
                            let func = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(o);
                            if JSFunction::has_closure_feedback_cell_array(func.arrow()) {
                                VectorJSFunctionHandle::push_back_move(
                                    &raw mut funcs_needing_feedback_vector,
                                    Handle::<JSFunction>::with_object(func, isolate),
                                );
                            }
                        } else if is_binary_mode(mode) && is_shared_function_info_heap_object(o) {
                            // If collecting binary coverage, reset
                            // SFI::has_reported_binary_coverage to avoid optimizing / inlining
                            // functions before they have reported coverage.
                            let shared =
                                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(o);
                            SharedFunctionInfo::set_has_reported_binary_coverage(shared.arrow(), false);
                        } else if is_feedback_vector_heap_object(o) {
                            // In any case, clear any collected invocation counts.
                            FeedbackVector::clear_invocation_count(
                                cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(o).arrow(),
                                RELAXED_STORE,
                            );
                        }
                        o = HeapObjectIterator::next(heap_iterator);
                    }
                }
                let mut begin = VectorJSFunctionHandle::begin_mut(&raw mut funcs_needing_feedback_vector);
                let end = VectorJSFunctionHandle::end_mut(&raw mut funcs_needing_feedback_vector);
                while !eq_wrap_iter::<Handle<JSFunction>>(begin, end) {
                    let func = DirectHandle::<JSFunction>::from_handle(*begin.deref());
                    let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                        JSFunction::shared(func.arrow().arrow().arrow()).arrow(),
                        isolate,
                    );
                    check!(is_compiled_scope.is_compiled(), c"is_compiled_scope.is_compiled()");
                    JSFunction::ensure_feedback_vector(isolate, func, &raw mut is_compiled_scope);
                    __wrap_iter::<*mut Handle<JSFunction>>::inc(&raw mut begin);
                }
                // Root all feedback vectors to avoid early collection.
                Isolate::maybe_initialize_vector_list_from_heap(isolate);
            }
        }
        Isolate::set_code_coverage_mode(isolate, mode);
    }
}
