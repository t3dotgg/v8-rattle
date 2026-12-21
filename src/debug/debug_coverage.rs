// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-coverage.cc, src/debug/debug-coverage.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::{__unwrap_iter_impl, sort, sort_with_comp};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{DefaultDeleteArray, NewWith3Values, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::vector::{VectorJSFunctionHandle, VectorScriptHandle, vector};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, KeyEqualityMatcher, TemplateHashMapImplObject,
};
use crate::src::base::logging::check;
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::common::globals::{NO_SOURCE_POSITION, RELAXED_STORE};
use crate::src::debug::interface_types::CoverageMode;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::JavaScriptStackFrameIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, handle};
use crate::src::heap::heap::{HeapObjectIterator, HeapObjectsFiltering};
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::ArrayList;
use crate::src::objects::heap_object::{
    HeapObject, is_feedback_vector_heap_object, is_js_function_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::{Script, ScriptIterator, ScriptType};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::printf;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::StringBuilder;
use crate::src::wasm::wasm_code_manager::NativeModule;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageBlock {
    pub start: i32,
    pub end: i32,
    pub count: u32,
}

impl CoverageBlock {
    #[inline]
    pub unsafe fn with_start(s: i32, e: i32, c: u32) -> Self { Self { start: s, end: e, count: c } }

    #[inline]
    pub unsafe fn new() -> Self { Self::with_start(NO_SOURCE_POSITION, NO_SOURCE_POSITION, 0) }
}

rt::forward!(CoverageBlock as NewWith3Values<i32, i32, u32>: new(s: i32, e: i32, c: u32) -> Self = Self::with_start);
rt::forward!(CoverageBlock as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageFunction {
    pub start: i32,
    pub end: i32,
    pub count: u32,
    pub name: Handle_2<String>,
    /// Blocks are sorted by start position, from outer to inner blocks.
    pub blocks: vector<CoverageBlock, allocator<CoverageBlock>>,
    pub has_block_coverage: bool,
}

impl CoverageFunction {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            start: other.start,
            end: other.end,
            count: other.count,
            name: other.name,
            blocks: vector::new_copy(other.blocks.p()),
            has_block_coverage: other.has_block_coverage,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            start: other.start,
            end: other.end,
            count: other.count,
            name: other.name,
            blocks: vector::new_move(other.blocks.p()),
            has_block_coverage: other.has_block_coverage,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.blocks.destroy(); }
}

rt::forward!(CoverageFunction as NewWithZone<Ptr<CoverageFunction>, false, (), (), (), false>: new(other: Ptr<CoverageFunction>) -> Self = Self::new_move);

impl CoverageFunction {
    #[inline]
    pub unsafe fn new(s: i32, e: i32, c: u32, n: Handle_2<String>) -> Self {
        Self { start: s, end: e, count: c, name: n, blocks: vector::new(), has_block_coverage: false }
    }

    #[inline]
    pub unsafe fn has_non_empty_source_range(&self) -> bool { self.start < self.end && self.start >= 0 }

    #[inline]
    pub unsafe fn has_blocks(&self) -> bool { !self.blocks.empty() }
}

impl rt::Destroy for CoverageFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageFunction) { CoverageFunction::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageScript {
    pub script: Handle_2<Script>,
    /// Functions are sorted by start position, from outer to inner function.
    pub functions: vector<CoverageFunction, allocator<CoverageFunction>>,
}

impl CoverageScript {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { script: other.script, functions: vector::new_move(other.functions.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.functions.destroy_2(); }
}

rt::forward!(CoverageScript as NewWithZone<Ptr<CoverageScript>, false, (), (), (), false>: new(other: Ptr<CoverageScript>) -> Self = Self::new_move);

impl CoverageScript {
    /// Initialize top-level function in case it has been garbage-collected.
    #[inline]
    pub unsafe fn new(s: Handle_2<Script>) -> Self { Self { script: s, functions: vector::new() } }
}

rt::forward!(CoverageScript as NewWithZone<Handle_2<Script>, false, (), (), (), false>: new(s: Handle_2<Script>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coverage {
    pub base: vector<CoverageScript, allocator<CoverageScript>>,
}

rt::derives!(Coverage, base: vector<CoverageScript, allocator<CoverageScript>>);

impl Coverage {
    #[inline]
    pub unsafe fn destroy(&self) { vector::<CoverageScript, allocator<CoverageScript>>::destroy_2(self); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: vector::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedToCounterMap {
    pub base: TemplateHashMapImplObject,
}

rt::derives!(SharedToCounterMap, base: TemplateHashMapImplObject);

impl SharedToCounterMap {
    #[inline]
    pub unsafe fn construct(&self) {
        TemplateHashMapImplObject::construct_with_initial_capacity(
            self,
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(KeyEqualityMatcher<TaggedObject>),
            rt::zeroed!(DefaultAllocationPolicy),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { TemplateHashMapImplObject::destroy(self); }

    #[inline]
    pub unsafe fn add(&self, key: Tagged<SharedFunctionInfo>, count: u32) {
        let entry = self.lookup_or_insert_with_value_func::<i32, 0>(key.p(), Self::hash(key), || -> i32 { 0 });
        let old_count = entry.value;
        if u32::MAX - count < old_count {
            entry.m().value = u32::MAX;
        } else {
            entry.m().value = old_count.wrapping_add(count);
        }
    }

    #[inline]
    pub unsafe fn get(&self, key: Tagged<SharedFunctionInfo>) -> u32 {
        let entry = self.lookup(key.p(), Self::hash(key));
        if entry.is_null() {
            return 0;
        }
        entry.value
    }

    #[inline]
    pub unsafe fn hash(key: Tagged<SharedFunctionInfo>) -> u32 { key.base.base.ptr() as u32 }
}

impl rt::Destroy for SharedToCounterMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedToCounterMap) { SharedToCounterMap::destroy(&*this) }
}

pub unsafe fn start_position(info: Tagged<SharedFunctionInfo>) -> i32 {
    let mut start = info.function_token_position();
    if start == NO_SOURCE_POSITION {
        start = info.start_position();
    }
    start
}

pub unsafe fn compare_coverage_block(a: CoverageBlock, b: CoverageBlock) -> bool {
    rt::dcheck!(NO_SOURCE_POSITION != a.start);
    rt::dcheck!(NO_SOURCE_POSITION != b.start);
    if a.start == b.start {
        return a.end > b.end;
    }
    a.start < b.start
}

pub unsafe fn compare_coverage_block_plain(p0: *const CoverageBlock, p1: *const CoverageBlock) -> bool {
    compare_coverage_block(*p0, *p1)
}

pub unsafe fn sort_block_data(v: Ptr<vector<CoverageBlock, allocator<CoverageBlock>>>) {
    // Sort according to the block nesting structure.
    sort_with_comp::<
        _,
        Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
        Ptr<CoverageBlock>,
        _,
        _,
        __unwrap_iter_impl<__wrap_iter<Ptr<CoverageBlock>>>,
    >(v.begin_mut(), v.end_mut(), Some(compare_coverage_block_plain));
}

pub unsafe fn get_sorted_block_data(
    ret: Ptr<vector<CoverageBlock, allocator<CoverageBlock>>>,
    isolate: Ptr<Isolate>,
    shared: Tagged<SharedFunctionInfo>,
) {
    // DCHECK(shared->has_coverage_info(isolate));
    let coverage_info = cast::<CoverageInfo, Union<CoverageInfo, Undefined>, _, Tagged<CoverageInfo>>(
        shared.get_debug_info(isolate).coverage_info(),
    );
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    if coverage_info.slot_count() == 0 {
        core::mem::forget(_result);
        return;
    }
    let mut i: i32 = 0;
    while i < coverage_info.slot_count() {
        let start_pos = coverage_info.slots_start_source_position(i);
        let until_pos = coverage_info.slots_end_source_position(i);
        let count = coverage_info.slots_block_count(i);
        rt::dcheck!(NO_SOURCE_POSITION != start_pos);
        ret.emplace_back_with_3_args_2::<Ptr<i32>, Ptr<i32>, Ptr<i32>, _, _, _>(start_pos, until_pos, count);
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
    pub function: Ptr<CoverageFunction>,
    pub nesting_stack: vector<CoverageBlock, allocator<CoverageBlock>>,
    pub ended: bool,
    pub delete_current: bool,
    pub read_index: i32,
    pub write_index: i32,
}

impl CoverageBlockIterator {
    #[inline]
    pub unsafe fn new(function: Ptr<CoverageFunction>) -> Self {
        // DCHECK(std::is_sorted(function->blocks.begin(), function->blocks.end(), compare_coverage_block));
        Self {
            function,
            nesting_stack: vector::new(),
            ended: false,
            delete_current: false,
            read_index: -1,
            write_index: -1,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.finalize();
        // DCHECK(std::is_sorted(function->blocks.begin(), function->blocks.end(), compare_coverage_block));
        self.nesting_stack.destroy();
    }

    #[inline]
    pub unsafe fn has_next(&self) -> bool { self.read_index.wrapping_add(1) < self.function.blocks.size() as i32 }

    #[inline]
    pub unsafe fn next(&self) -> bool {
        if !self.has_next() {
            if !self.ended {
                self.maybe_write_current();
            }
            self.m().ended = true;
            return false;
        }
        // If a block has been deleted, subsequent iteration moves trailing blocks
        // to their updated position within the array.
        self.maybe_write_current();
        if self.read_index == -1 {
            // Initialize the nesting stack with the function range.
            self.nesting_stack.emplace_back_with_3_args(self.function.start, self.function.end, self.function.count);
        } else if !self.delete_current {
            self.nesting_stack.emplace_back_with_arg::<Ptr<CoverageBlock>, _>(*self.get_block());
        }
        self.m().delete_current = false;
        self.m().read_index = self.read_index.wrapping_add(1);
        // DCHECK(is_active());
        let block = self.get_block();
        while self.nesting_stack.size() > 1 && self.nesting_stack.back_mut().end <= block.start {
            self.nesting_stack.pop_back();
        }
        rt::dcheck!(!(block.start >= self.function.end) || block.end == NO_SOURCE_POSITION);
        rt::dcheck!(block.start != NO_SOURCE_POSITION);
        rt::dcheck!(block.end <= self.get_parent().end);
        true
    }

    #[inline]
    // DCHECK(is_active());
    pub unsafe fn get_block(&self) -> Ptr<CoverageBlock> { self.function.blocks.index_mut(self.read_index as usize) }

    #[inline]
    // DCHECK(is_active());
    // DCHECK(has_next());
    pub unsafe fn get_next_block(&self) -> Ptr<CoverageBlock> {
        self.function.blocks.index_mut(self.read_index.wrapping_add(1) as usize)
    }

    #[inline]
    // DCHECK(is_active());
    // DCHECK_GT(read_index, 0);
    pub unsafe fn get_previous_block(&self) -> Ptr<CoverageBlock> {
        self.function.blocks.index_mut(self.read_index.wrapping_sub(1) as usize)
    }

    #[inline]
    // DCHECK(is_active());
    pub unsafe fn get_parent(&self) -> Ptr<CoverageBlock> { self.nesting_stack.back_mut() }

    #[inline]
    // DCHECK(is_active());
    pub unsafe fn has_sibling_or_child(&self) -> bool {
        self.has_next() && self.get_next_block().start < self.get_parent().end
    }

    #[inline]
    // DCHECK(has_sibling_or_child());
    // DCHECK(is_active());
    pub unsafe fn get_sibling_or_child(&self) -> Ptr<CoverageBlock> { self.get_next_block() }

    /// A range is considered to be at top level if its parent range is the
    /// function range.
    #[inline]
    pub unsafe fn is_top_level(&self) -> bool { self.nesting_stack.size() == 1 }

    #[inline]
    pub unsafe fn delete_block(&self) {
        rt::dcheck!(!self.delete_current);
        // DCHECK(is_active());
        self.m().delete_current = true;
    }

    #[inline]
    pub unsafe fn maybe_write_current(&self) {
        if self.delete_current {
            return;
        }
        if self.read_index >= 0 && self.write_index != self.read_index {
            *self.function.blocks.index_mut(self.write_index as usize).m() =
                *self.function.blocks.index_mut(self.read_index as usize);
        }
        self.m().write_index = self.write_index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn finalize(&self) {
        while self.next() {
            // Just iterate to the end.
        }
        self.function.blocks.resize(self.write_index as usize);
    }
}

impl rt::Destroy for CoverageBlockIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageBlockIterator) { CoverageBlockIterator::destroy(&*this) }
}

pub unsafe fn have_same_source_range(lhs: CoverageBlock, rhs: CoverageBlock) -> bool {
    lhs.start == rhs.start && lhs.end == rhs.end
}

pub unsafe fn merge_duplicate_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() && iter.has_next() {
        let block = iter.get_block();
        let next_block = iter.get_next_block();
        if !have_same_source_range(*block, *next_block) {
            continue;
        }
        rt::dcheck!(NO_SOURCE_POSITION != block.end); // Non-singleton range.
        next_block.m().count = block.count.max(next_block.count);
        iter.delete_block();
    }
}

/// Rewrite position singletons (produced by unconditional control flow
/// like return statements, and by continuation counters) into source
/// ranges that end at the next sibling range or the end of the parent
/// range, whichever comes first.
pub unsafe fn rewrite_position_singletons_to_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        let parent = iter.get_parent();
        if block.start >= function.end {
            rt::dcheck!(block.end == NO_SOURCE_POSITION);
            iter.delete_block();
        } else if block.end == NO_SOURCE_POSITION {
            // The current block ends at the next sibling block (if it exists) or the
            // end of the parent block otherwise.
            if iter.has_sibling_or_child() {
                block.m().end = iter.get_sibling_or_child().start;
            } else if iter.is_top_level() {
                // See https://crbug.com/v8/6661. Functions are special-cased because
                // we never want the closing brace to be uncovered. This is mainly to
                // avoid a noisy UI.
                block.m().end = parent.end.wrapping_sub(1);
            } else {
                block.m().end = parent.end;
            }
        }
    }
}

pub unsafe fn merge_consecutive_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        if iter.has_sibling_or_child() {
            let sibling = iter.get_sibling_or_child();
            if sibling.start == block.end && sibling.count == block.count {
                // Best-effort: this pass may miss mergeable siblings in the presence of
                // child blocks.
                sibling.m().start = block.start;
                iter.delete_block();
            }
        }
    }
}

pub unsafe fn merge_nested_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        let parent = iter.get_parent();
        if parent.count == block.count {
            // Transformation may not be valid if sibling blocks exist with a
            // differing count.
            iter.delete_block();
        }
    }
}

pub unsafe fn rewrite_function_scope_counter(function: Ptr<CoverageFunction>) {
    // Every function must have at least the top-level function counter.
    // DCHECK(!function->blocks.empty());
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    if iter.next() {
        rt::dcheck!(iter.is_top_level());
        let block = iter.get_block();
        if block.start == SourceRange::FUNCTION_LITERAL_SOURCE_POSITION
            && block.end == SourceRange::FUNCTION_LITERAL_SOURCE_POSITION
        {
            // If a function-scope block exists, overwrite the function count. It has
            // a more reliable count than what we get from the FeedbackVector (which
            // is imprecise e.g. for generator functions and optimized code).
            function.m().count = block.count;
            // Then delete it; for compatibility with non-block coverage modes, the
            // function-scope block is expected in CoverageFunction, not as a
            // CoverageBlock.
            iter.delete_block();
        }
    }
}

pub unsafe fn filter_aliased_singletons(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    iter.next(); // Advance once since we reference the previous block later.
    while iter.next() {
        let previous_block = iter.get_previous_block();
        let block = iter.get_block();
        let is_singleton = block.end == NO_SOURCE_POSITION;
        let aliases_start = block.start == previous_block.start;
        if is_singleton && aliases_start {
            // The previous block must have a full range since duplicate singletons
            // have already been merged.
            rt::dcheck!(previous_block.end != NO_SOURCE_POSITION);
            // Likewise, the next block must have another start position since
            // singletons are sorted to the end.
            rt::dcheck!(!iter.has_next() || iter.get_next_block().start != block.start);
            iter.delete_block();
        }
    }
}

pub unsafe fn filter_uncovered_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        let parent = iter.get_parent();
        if block.count == 0 && parent.count == 0 {
            iter.delete_block();
        }
    }
}

pub unsafe fn filter_empty_ranges(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        if block.start == block.end {
            iter.delete_block();
        }
    }
}

pub unsafe fn clamp_to_binary(function: Ptr<CoverageFunction>) {
    rt::scoped!(CoverageBlockIterator, iter = CoverageBlockIterator::new(function));
    while iter.next() {
        let block = iter.get_block();
        if block.count > 0 {
            block.m().count = 1;
        }
    }
}

pub unsafe fn reset_all_block_counts(isolate: Ptr<Isolate>, shared: Tagged<SharedFunctionInfo>) {
    // DCHECK(shared->has_coverage_info(isolate));
    let coverage_info = cast::<CoverageInfo, Union<CoverageInfo, Undefined>, _, Tagged<CoverageInfo>>(
        shared.get_debug_info(isolate).coverage_info(),
    );
    let mut i: i32 = 0;
    while i < coverage_info.slot_count() {
        coverage_info.reset_block_count(i);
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
    isolate: Ptr<Isolate>,
    function: Ptr<CoverageFunction>,
    info: Tagged<SharedFunctionInfo>,
    mode: CoverageMode,
) {
    rt::dcheck!(is_block_mode(mode));
    // Functions with empty source ranges are not interesting to report. This can
    // happen e.g. for internally-generated functions like class constructors.
    if !function.has_non_empty_source_range() {
        return;
    }
    function.m().has_block_coverage = true;
    {
        rt::object!(vector<CoverageBlock, allocator<CoverageBlock>>, t = get_sorted_block_data(isolate, info));
        function.blocks.assign_move(t);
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
    if !function.has_blocks() {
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
    sort_block_data(function.blocks.p());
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
    isolate: Ptr<Isolate>,
    function: Ptr<CoverageFunction>,
    info: Tagged<SharedFunctionInfo>,
    mode: CoverageMode,
) {
    collect_block_coverage_internal(isolate, function, info, mode);
    // Reset all counters on the DebugInfo to zero.
    reset_all_block_counts(isolate, info);
}

pub unsafe fn print_block_coverage(
    function: Ptr<CoverageFunction>,
    info: Tagged<SharedFunctionInfo>,
    has_nonempty_source_range: bool,
    function_is_relevant: bool,
) {
    // DCHECK(v8_flags.trace_block_coverage);
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        function_name = function.name.to_c_string(Ptr::null())
    );
    printf(
        c"Coverage for function='%s', SFI=%p, has_nonempty_source_range=%d, function_is_relevant=%d\n".p(),
        rt::va!(
            function_name.get(),
            Ptr::new(info.base.base.ptr() as *mut rt::c_void),
            has_nonempty_source_range as i32,
            function_is_relevant as i32
        ),
    );
    printf(c"{start: %d, end: %d, count: %d}\n".p(), rt::va!(function.start, function.end, function.count));
    for block in rt::each(function.blocks.begin().__i, function.blocks.end().__i) {
        printf(c"{start: %d, end: %d, count: %d}\n".p(), rt::va!(block.start, block.end, block.count));
    }
}

pub unsafe fn collect_and_maybe_reset_counts(
    isolate: Ptr<Isolate>,
    counter_map: Ptr<SharedToCounterMap>,
    coverage_mode: CoverageMode,
) {
    let reset_count = !matches!(coverage_mode, CoverageMode::BestEffort);
    match isolate.code_coverage_mode() {
        CoverageMode::BlockBinary
        | CoverageMode::BlockCount
        | CoverageMode::PreciseBinary
        | CoverageMode::PreciseCount => {
            // Feedback vectors are already listed to prevent losing them to GC.
            // DCHECK(is_array_list(*isolate->factory()->feedback_vectors_for_profiling_tools()));
            let list = cast::<ArrayList, Object, _, Handle_2<ArrayList>>(
                isolate.factory().feedback_vectors_for_profiling_tools(),
            );
            let list_len = *Ptr::to(&mut list.ulength()).value_move();
            for i in 0..list_len {
                let vector = cast::<FeedbackVector, Object, _, Tagged<FeedbackVector>>(list.get(i));
                let shared = vector.shared_function_info();
                // DCHECK(shared->is_subject_to_debugging());
                let mut count = vector.invocation_count() as u32;
                if reset_count {
                    vector.clear_invocation_count(RELAXED_STORE);
                }
                (*counter_map).add(shared, count);
            }
        }
        CoverageMode::BestEffort => {
            // DCHECK(!is_array_list(*isolate->factory()->feedback_vectors_for_profiling_tools()));
            rt::dcheck!(matches!(coverage_mode, CoverageMode::BestEffort));
            rt::object!(
                heap_iterator = HeapObjectIterator::construct(isolate.heap_mut(), HeapObjectsFiltering::NoFiltering)
            );
            let mut current_obj = heap_iterator.next();
            while !current_obj.is_null() {
                'next: {
                    if !is_js_function_heap_object(current_obj) {
                        break 'next;
                    }
                    let func = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(current_obj);
                    let shared = func.shared();
                    if !shared.is_subject_to_debugging() {
                        break 'next;
                    }
                    if !(func.has_feedback_vector() || func.has_closure_feedback_cell_array()) {
                        break 'next;
                    }
                    let mut count: u32 = 0;
                    if func.has_feedback_vector() {
                        count = func.feedback_vector().invocation_count() as u32;
                    } else if func.shared().has_bytecode_array()
                        && func.raw_feedback_cell().interrupt_budget()
                            < TieringManager::interrupt_budget_for(isolate, func, optional_2::new())
                    {
                        // We haven't allocated feedback vector, but executed the function
                        // atleast once. We don't have precise invocation count here.
                        count = 1;
                    }
                    (*counter_map).add(shared, count);
                }
                current_obj = heap_iterator.next();
            }
            // Also check functions on the stack to collect the count map. With lazy
            // feedback allocation we may miss counting functions if the feedback
            // vector wasn't allocated yet and the function's interrupt budget wasn't
            // updated (i.e. it didn't execute return / jump).
            rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
            while !it.done() {
                'next: {
                    let shared = it.frame().function().shared();
                    if counter_map.get(shared) != 0 {
                        break 'next;
                    }
                    (*counter_map).add(shared, 1);
                }
                it.advance();
            }
        }
    }
}

/// A {SFI, count} tuple is used to sort by source range (stored on
/// the SFI) and call count (in the counter map).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoAndCount {
    pub info: Handle_2<SharedFunctionInfo>,
    pub count: u32,
    pub start: i32,
    pub end: i32,
}

impl SharedFunctionInfoAndCount {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().info = other.info;
        self.m().count = other.count;
        self.m().start = other.start;
        self.m().end = other.end;
        self.p()
    }

    #[inline]
    pub unsafe fn new(info: Handle_2<SharedFunctionInfo>, count: u32) -> Self {
        Self { info, count, start: start_position(info.deref()), end: info.end_position() }
    }

    /// Sort by:
    /// - start, ascending.
    /// - end, descending.
    /// - info.is_toplevel() first
    /// - count, descending.
    #[inline]
    pub unsafe fn lt(&self, that: Ptr<Self>) -> bool {
        if self.start != that.start {
            return self.start < that.start;
        }
        if self.end != that.end {
            return self.end > that.end;
        }
        if self.info.is_toplevel() != that.info.is_toplevel() {
            return self.info.is_toplevel();
        }
        self.count > that.count
    }
}

rt::forward!(SharedFunctionInfoAndCount as NewWithObject<Handle_2<SharedFunctionInfo>, u32>: new(info: Handle_2<SharedFunctionInfo>, count: u32) -> Self = Self::new);

impl Coverage {
    /// Collecting precise coverage only works if the modes PreciseCount or
    /// PreciseBinary is selected. The invocation count is reset on collection.
    /// In case of PreciseCount, an updated count since last collection is
    /// returned. In case of PreciseBinary, a count of 1 is returned if a
    /// function has been executed for the first time since last collection.
    pub unsafe fn collect_precise(isolate: Ptr<Isolate>) -> unique_ptr<Self, default_delete<Self>> {
        rt::dcheck!(!isolate.is_best_effort_code_coverage());
        let mut result = Self::collect(isolate, isolate.code_coverage_mode());
        let _result = rt::guard(result.p());
        if isolate.is_precise_binary_code_coverage() || isolate.is_block_binary_code_coverage() {
            // We do not have to hold onto feedback vectors for invocations we already
            // reported. So we can reset the list.
            isolate.set_feedback_vectors_for_profiling_tools(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).empty_array_list().base.base.base,
            ));
        }
        core::mem::forget(_result);
        result
    }

    /// Collecting best effort coverage always works, but may be imprecise
    /// depending on selected mode. The invocation count is not reset.
    pub unsafe fn collect_best_effort(isolate: Ptr<Isolate>) -> unique_ptr<Self, default_delete<Self>> {
        Self::collect(isolate, CoverageMode::BestEffort)
    }

    pub unsafe fn collect_wasm_data(isolate: Ptr<Isolate>) -> unique_ptr<Self, default_delete<Self>> {
        // Unsupported if jitless mode is enabled at build-time since related
        // optimizations deactivate invocation count updates.
        check!(!false, c"!V8_JITLESS_BOOL");
        // Iterate shared function infos of every script and build a mapping
        // between source ranges and invocation counts.
        let mut result = unique_ptr::<Self, default_delete<Self>>::with_ptr(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(),
        ));
        let _result = rt::guard(result.p());
        // We cannot allocate inside the iterator, so we temporarily store function
        // names as std::strings in this vector.
        rt::scoped!(vector<string, allocator<string>>, function_names = vector::<string, allocator<string>>::new());
        {
            rt::local!(script_it = ScriptIterator::construct(isolate));
            let mut script = script_it.next();
            while !script.base.is_null() {
                'next: {
                    if !matches!(script.type_(), ScriptType::Wasm) {
                        break 'next;
                    }
                    // Create and add new script data.
                    result.emplace_back_with_arg_3::<Handle_2<Script>, Handle_2<Script>>(Ptr::to(&mut handle::<
                        _,
                        Handle_2<Script>,
                    >(
                        script, isolate,
                    )));
                    let functions = result.back_mut().functions.p();
                    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = script.wasm_native_module());
                    let wasm_module = native_module.arrow_mut().module();
                    let coverage_data = native_module.arrow_mut().coverage_data().get();
                    let mut declared_function_index: i32 = 0;
                    while declared_function_index < coverage_data.function_count() as i32 {
                        {
                            let function_index =
                                declared_function_index.wrapping_add(wasm_module.num_imported_functions as i32);
                            rt::object!(sb = StringBuilder::construct());
                            rt::object!(
                                names_provider =
                                    NamesProvider::construct(wasm_module, native_module.arrow_mut().wire_bytes())
                            );
                            names_provider.print_function_name(
                                sb,
                                function_index as u32,
                                FunctionNamesBehavior::DevTools,
                                IndexAsComment::DontPrintIndex,
                            );
                            function_names.emplace_back_move(Ptr::to(&mut sb.start()), Ptr::to(&mut sb.length()));
                            rt::scoped!(
                                CoverageFunction,
                                function = CoverageFunction::new(
                                    0,
                                    0,
                                    0,
                                    Handle_2::from_handle(isolate.factory().empty_string())
                                )
                            );
                            let function_coverage =
                                coverage_data.get_function_coverage_data(declared_function_index as usize);
                            if !function_coverage.is_null() {
                                let code_ranges = function_coverage.code_ranges();
                                for i_code_range in 0..code_ranges.size() {
                                    let code_range = *code_ranges.index(i_code_range);
                                    let counters = function_coverage.counters();
                                    // DCHECK_LT(i_code_range, counters.size());
                                    function.blocks.emplace_back_with_3_args(
                                        code_range.start,
                                        code_range.end,
                                        *counters.index(i_code_range),
                                    );
                                }
                            }
                            functions.emplace_back_with_arg_2::<Ptr<CoverageFunction>, CoverageFunction>(function.p());
                        }
                        declared_function_index += 1;
                    }
                    // Remove entries for scripts that have no coverage.
                    if functions.empty() {
                        result.pop_back_2();
                    }
                }
                script = script_it.next();
            }
        }
        let mut i_name: usize = 0;
        let range = result.deref();
        for script in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            for function in rt::each(script.functions.begin_mut().__i, script.functions.end_mut().__i) {
                function.m().name =
                    isolate.factory().internalize_utf8_string(function_names.index_mut(i_name).to_basic_string_view());
                i_name = i_name.wrapping_add(1);
            }
        }
        // DCHECK_EQ(function_names.size(), i_name);
        core::mem::forget(_result);
        result
    }

    pub unsafe fn collect(
        isolate: Ptr<Isolate>,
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
        let mut result = unique_ptr::<Self, default_delete<Self>>::with_ptr(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            Self::new(),
        ));
        let _result = rt::guard(result.p());
        rt::scoped!(VectorScriptHandle, scripts = VectorScriptHandle::new());
        rt::local!(script_it = ScriptIterator::construct(isolate));
        let mut script = script_it.next();
        while !script.base.is_null() {
            if script.is_user_java_script() {
                scripts.push_back_move(handle::<_, Handle_2<Script>>(script, isolate));
            }
            script = script_it.next();
        }
        for mut script in rt::values(scripts.begin_mut().__i, scripts.end_mut().__i) {
            // Create and add new script data.
            result.emplace_back_with_arg_3::<Ptr<Handle_2<Script>>, Handle_2<Script>>(script.p());
            let functions = result.back_mut().functions.p();
            rt::scoped!(vector<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>, sorted = vector::<SharedFunctionInfoAndCount, allocator<SharedFunctionInfoAndCount>>::new());
            {
                // Sort functions by start position, from outer to inner functions.
                rt::local!(infos = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
                let mut info = infos.next();
                while !info.base.is_null() {
                    sorted.emplace_back_with_2_args_3(
                        handle::<_, Handle_2<SharedFunctionInfo>>(info, isolate),
                        counter_map.get(info),
                    );
                    info = infos.next();
                }
                sort::<
                    _,
                    Ptr<SharedFunctionInfoAndCount>,
                    _,
                    __unwrap_iter_impl<__wrap_iter<Ptr<SharedFunctionInfoAndCount>>>,
                >(sorted.begin_mut(), sorted.end_mut());
            }
            // Stack to track nested functions, referring function by index.
            rt::scoped!(vector<usize, allocator<usize>>, nesting = vector::<usize, allocator<usize>>::new());
            // Use sorted list to reconstruct function nesting.
            for v in rt::each(sorted.begin_mut().__i, sorted.end_mut().__i) {
                let mut info = <DirectHandle<SharedFunctionInfo>>::from_handle(v.info);
                let start = v.start;
                let end = v.end;
                let mut count = v.count;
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
                while !nesting.empty() && functions.at_mut(*nesting.back_mut()).end <= start {
                    nesting.pop_back();
                }
                if count != 0 {
                    match collection_mode {
                        CoverageMode::BlockCount | CoverageMode::PreciseCount => {}
                        CoverageMode::BlockBinary | CoverageMode::PreciseBinary => {
                            count = if info.has_reported_binary_coverage() { 0i32 } else { 1i32 } as u32;
                            info.set_has_reported_binary_coverage(true);
                        }
                        CoverageMode::BestEffort => {
                            count = 1;
                        }
                    }
                }
                let name = SharedFunctionInfo::debug_name(isolate, info, AllowAllocation::new(true));
                rt::scoped!(CoverageFunction, function = CoverageFunction::new(start, end, count, name));
                if is_block_mode(collection_mode) && info.has_coverage_info(isolate) {
                    collect_block_coverage(isolate, function.p(), info.deref(), collection_mode);
                }
                // Only include a function range if itself or its parent function is
                // covered, or if it contains non-trivial block coverage.
                let is_covered = count != 0;
                let parent_is_covered = !nesting.empty() && functions.at_mut(*nesting.back_mut()).count != 0;
                let has_block_coverage = !function.blocks.empty();
                let function_is_relevant = is_covered || parent_is_covered || has_block_coverage;
                // It must also have a non-empty source range (otherwise it is not
                // interesting to report).
                let has_nonempty_source_range = function.has_non_empty_source_range();
                if has_nonempty_source_range && function_is_relevant {
                    nesting.push_back_usize(functions.size());
                    functions.emplace_back_with_arg_2::<Ptr<CoverageFunction>, CoverageFunction>(function.p());
                }
                if V8_FLAGS.trace_block_coverage.to_value() {
                    print_block_coverage(function.p(), info.deref(), has_nonempty_source_range, function_is_relevant);
                }
            }
            // Remove entries for scripts that have no coverage.
            if functions.empty() {
                result.pop_back_2();
            }
        }
        core::mem::forget(_result);
        result
    }

    pub unsafe fn select_mode(isolate: Ptr<Isolate>, mode: CoverageMode) {
        if mode != isolate.code_coverage_mode() {
            // Changing the coverage mode can change the bytecode that would be
            // generated for a function, which can interfere with lazy source positions,
            // so just force source position collection whenever there's such a change.
            isolate.collect_source_positions_for_all_bytecode_arrays();
            // Changing the coverage mode changes the generated bytecode and hence it is
            // not safe to flush bytecode. Set a flag here, so we can disable bytecode
            // flushing.
            isolate.set_disable_bytecode_flushing(true);
        }
        match mode {
            CoverageMode::BestEffort => {
                // Note that DevTools switches back to best-effort coverage once the
                // recording is stopped. Since we delete coverage infos at that point, any
                // following coverage recording (without reloads) will be at function
                // granularity.
                isolate.debug().remove_all_coverage_infos();
                isolate.set_feedback_vectors_for_profiling_tools(TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                ));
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
                        heap_iterator =
                            HeapObjectIterator::construct(isolate.heap_mut(), HeapObjectsFiltering::NoFiltering)
                    );
                    let mut o = heap_iterator.next();
                    while !o.is_null() {
                        if is_js_function_heap_object(o) {
                            let func = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(o);
                            if func.has_closure_feedback_cell_array() {
                                funcs_needing_feedback_vector.push_back_move(Handle_2::with_object(func, isolate));
                            }
                        } else if is_binary_mode(mode) && is_shared_function_info_heap_object(o) {
                            // If collecting binary coverage, reset
                            // SFI::has_reported_binary_coverage to avoid optimizing / inlining
                            // functions before they have reported coverage.
                            let shared = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(o);
                            shared.set_has_reported_binary_coverage(false);
                        } else if is_feedback_vector_heap_object(o) {
                            // In any case, clear any collected invocation counts.
                            cast::<FeedbackVector, HeapObject, _, Tagged<FeedbackVector>>(o)
                                .clear_invocation_count(RELAXED_STORE);
                        }
                        o = heap_iterator.next();
                    }
                }
                let begin = funcs_needing_feedback_vector.begin_mut();
                let end = funcs_needing_feedback_vector.end_mut();
                while !eq_wrap_iter(begin, end) {
                    let func = <DirectHandle<JSFunction>>::from_handle(*begin.deref());
                    let mut is_compiled_scope = func.shared().is_compiled_scope_isolate(isolate);
                    check!(is_compiled_scope.is_compiled(), c"is_compiled_scope.is_compiled()");
                    JSFunction::ensure_feedback_vector(isolate, func, is_compiled_scope.p());
                    begin.inc();
                }
                // Root all feedback vectors to avoid early collection.
                isolate.maybe_initialize_vector_list_from_heap();
            }
        }
        isolate.set_code_coverage_mode(mode);
    }
}
