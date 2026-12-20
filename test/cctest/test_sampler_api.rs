// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Tests the sampling API in include/v8.h
//
// From test/cctest/test-sampler-api.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_callbacks::{JitCodeEvent, JitCodeEventEventType, JitCodeEventOptions};
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_unwinder::{RegisterState, SampleInfo};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::map::{
    LazySynthThreeWayComparatorCodeEventEntryVoidPtrLess, MapCodeEventEntry, __map_const_iterator,
    eq_tree_const_iterator, ne,
};
use crate::lib::memory::allocator;
use crate::lib::string::{add_move_str, basic_string};
use crate::lib::tree::{TreeConstIteratorVoidPtrValueTypeCodeEventEntry, TreeNodeCodeEventEntry};
use crate::lib::utility::pair;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_2, check_le, cmp_eq_impl_i32_usize, cmp_eq_impl_usize, v8_fatal};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run, v8_str};
use crate::test_::cctest::copies::lib::utility::make_pair;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample {
    pub data: array<*mut rt::c_void, 255>,
    pub size: usize,
}

pub type SampleEnum = u32;
impl Sample {
    pub const FRAMES_LIMIT: SampleEnum = 255;

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).size = Self::FRAMES_LIMIT as usize; }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const rt::c_void {
        *array::<*mut rt::c_void, 255>::index_const(&raw const (*this).data, index)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size = size; }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut array<*mut rt::c_void, 255> { &raw mut (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingTestHelper {
    pub sample: Sample,
    pub sample_is_taken: bool,
    pub isolate: *mut Isolate,
    pub code_entries: MapCodeEventEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventEntry {
    pub name: basic_string<i8>,
    pub code_start: *const rt::c_void,
    pub code_len: usize,
}

impl rt::Destroy for CodeEventEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEventEntry) { CodeEventEntry::destroy(this) }
}

impl CodeEventEntry {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, &raw const (*p1).name);
        (*this).code_start = (*p1).code_start;
        (*this).code_len = (*p1).code_len;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).code_start = (*p1).code_start;
        (*this).code_len = (*p1).code_len;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl SamplingTestHelper {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test_function: *const basic_string<i8>) {
        Sample::construct(&raw mut (*this).sample);
        (*this).sample_is_taken = false;
        (*this).isolate = CcTest::isolate();
        MapCodeEventEntry::construct(&raw mut (*this).code_entries);
        check!((*SAMPLING_TEST_HELPER_INSTANCE.p()).is_null(), c"!instance_");
        *SAMPLING_TEST_HELPER_INSTANCE.p() = this;
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let global = ObjectTemplate::make((*this).isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            (*this).isolate,
            c"CollectSample".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                (*this).isolate,
                Some(Self::collect_sample),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        rt::object!(
            env = LocalContext::construct_with_isolate(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                global,
                Local::<Value>::new()
            )
        );
        Isolate::set_jit_code_event_handler(
            (*this).isolate,
            JitCodeEventOptions::JitCodeEventEnumExisting,
            Some(Self::jit_code_event_handler),
        );
        compile_run(v8_str(<basic_string<i8>>::c_str(test_function)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_jit_code_event_handler((*this).isolate, JitCodeEventOptions::JitCodeEventDefault, None);
        *SAMPLING_TEST_HELPER_INSTANCE.p() = std::ptr::null_mut::<Self>();
        MapCodeEventEntry::destroy::<TreeNodeCodeEventEntry, ()>(&raw mut (*this).code_entries);
    }

    #[inline]
    pub unsafe fn sample(this: *mut Self) -> *mut Sample { &raw mut (*this).sample }

    #[inline]
    pub unsafe fn find_event_entry(this: *mut Self, address: *const rt::c_void) -> *const CodeEventEntry {
        let mut it =
            __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeCodeEventEntry>::from___value_type_tree_iterator(
                MapCodeEventEntry::upper_bound::<
                    TreeNodeCodeEventEntry,
                    LazySynthThreeWayComparatorCodeEventEntryVoidPtrLess,
                    less<*const rt::c_void>,
                >(&raw mut (*this).code_entries, &raw const address),
            );
        if eq_tree_const_iterator::<*const rt::c_void, CodeEventEntry, TreeNodeCodeEventEntry>(
            it,
            __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeCodeEventEntry>::from___value_type_tree_iterator(
                MapCodeEventEntry::begin(&raw mut (*this).code_entries),
            ),
        ) {
            return std::ptr::null::<CodeEventEntry>();
        }
        let entry = &raw const (*__map_const_iterator::<TreeConstIteratorVoidPtrValueTypeCodeEventEntry>::arrow(
            __map_const_iterator::<TreeConstIteratorVoidPtrValueTypeCodeEventEntry>::dec(&raw mut it),
        ))
        .second;
        let code_end = ((*entry).code_start as *const u8).add((*entry).code_len) as *const rt::c_void;
        if address < code_end { entry } else { std::ptr::null::<CodeEventEntry>() }
    }

    #[inline]
    pub unsafe fn collect_sample(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        Self::do_collect_sample(*SAMPLING_TEST_HELPER_INSTANCE.p());
    }

    #[inline]
    pub unsafe fn jit_code_event_handler(event: *const JitCodeEvent) {
        Self::do_jit_code_event_handler(*SAMPLING_TEST_HELPER_INSTANCE.p(), event);
    }

    /// The JavaScript calls this function when on full stack depth.
    #[inline]
    pub unsafe fn do_collect_sample(this: *mut Self) {
        rt::object!(state = RegisterState::construct());
        (*state).pc = std::ptr::null_mut::<rt::c_void>();
        (*state).fp = state as *mut rt::c_void;
        (*state).sp = state as *mut rt::c_void;
        let mut info = rt::room!(SampleInfo);
        Isolate::get_stack_sample(
            (*this).isolate,
            state,
            array::<*mut rt::c_void, 255>::data(Sample::data(&raw mut (*this).sample)),
            Sample::size(&raw const (*this).sample),
            &raw mut info,
        );
        let frames_count = info.frames_count;
        check_le!(frames_count, Sample::size(&raw const (*this).sample), c"frames_count <= sample_.size()");
        Sample::set_size(&raw mut (*this).sample, frames_count);
        (*this).sample_is_taken = true;
    }

    #[inline]
    pub unsafe fn do_jit_code_event_handler(this: *mut Self, event: *const JitCodeEvent) {
        if (*this).sample_is_taken {
            return;
        }
        match (*event).type_ {
            JitCodeEventEventType::CODE_ADDED => {
                rt::object!(entry = CodeEventEntry::construct());
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s_and_n(
                        t.p(),
                        (*(*event).name()).str_,
                        (*(*event).name()).len,
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*entry).name, t.live());
                }
                (*entry).code_start = (*event).code_start;
                (*entry).code_len = (*event).code_len;
                {
                    rt::temp!(t, pair<*const rt::c_void, CodeEventEntry>);
                    make_pair(t.p(), (*entry).code_start, entry);
                    MapCodeEventEntry::insert(&raw mut (*this).code_entries, t.live());
                }
            }
            JitCodeEventEventType::CODE_MOVED => {
                let it = MapCodeEventEntry::find(
                    &raw mut (*this).code_entries,
                    &raw const (*event).code_start as *const *const rt::c_void,
                );
                check!(
                    ne::<*const rt::c_void, CodeEventEntry, TreeNodeCodeEventEntry>(
                        it,
                        MapCodeEventEntry::end(&raw mut (*this).code_entries)
                    ),
                    c"it != code_entries_.end()"
                );
                MapCodeEventEntry::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                    &raw mut (*this).code_entries,
                    it,
                );
                rt::object!(entry = CodeEventEntry::construct());
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s_and_n(
                        t.p(),
                        (*(*event).name()).str_,
                        (*(*event).name()).len,
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::assign_move(&raw mut (*entry).name, t.live());
                }
                (*entry).code_start = *(*event).new_code_start();
                (*entry).code_len = (*event).code_len;
                {
                    rt::temp!(t, pair<*const rt::c_void, CodeEventEntry>);
                    make_pair(t.p(), (*entry).code_start, entry);
                    MapCodeEventEntry::insert(&raw mut (*this).code_entries, t.live());
                }
            }
            JitCodeEventEventType::CODE_REMOVED => {
                MapCodeEventEntry::erase_k_2(
                    &raw mut (*this).code_entries,
                    &raw const (*event).code_start as *const *const rt::c_void,
                );
            }
            _ => {}
        }
    }
}

impl rt::Destroy for SamplingTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingTestHelper) { SamplingTestHelper::destroy(this) }
}

impl ConstructCopy<*const CodeEventEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for CodeEventEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { CodeEventEntry::construct_copy(this, p1) }
}

impl ConstructCopy<*mut CodeEventEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for CodeEventEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CodeEventEntry::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CodeEventEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CodeEventEntry::destroy(this) }
}

pub static SAMPLING_TEST_HELPER_INSTANCE: rt::Global<*mut SamplingTestHelper> = rt::Global::zeroed();

/// A JavaScript function which takes stack depth
/// (minimum value 2) as an argument.
/// When at the bottom of the recursion,
/// the JavaScript code calls into C++ test code,
/// waiting for the sampler to take a sample.
pub static TEST_FUNCTION: rt::Global<*const i8> = rt::Global::new(
    c"function func(depth) {  if (depth == 2) CollectSample();  else return func(depth - 1);}".as_ptr(),
);

pub unsafe fn test_stack_depth_is_consistent() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), *TEST_FUNCTION.p(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            c"func(8);".as_ptr(),
        );
        SamplingTestHelper::construct(helper, t_2.live());
    }
    let _helper = rt::guard(helper);
    let _cmp = cmp_eq_impl_i32_usize(8, Sample::size(SamplingTestHelper::sample(helper)));
    rt::check!(_cmp, v8_fatal, c"8 == helper.sample().size()");
}

pub static REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_depth_is_consistent() {
    CcTest::construct(
        REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT.p(),
        Some(test_stack_depth_is_consistent),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackDepthIsConsistent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT.p());
}

pub unsafe fn test_stack_depth_does_not_exceed_max_value() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), *TEST_FUNCTION.p(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            c"func(300);".as_ptr(),
        );
        SamplingTestHelper::construct(helper, t_2.live());
    }
    let _helper = rt::guard(helper);
    let _cmp = cmp_eq_impl_usize(Sample::FRAMES_LIMIT, Sample::size(SamplingTestHelper::sample(helper)));
    rt::check!(_cmp, v8_fatal, c"Sample::kFramesLimit == helper.sample().size()");
}

pub static REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_depth_does_not_exceed_max_value() {
    CcTest::construct(
        REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE.p(),
        Some(test_stack_depth_does_not_exceed_max_value),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackDepthDoesNotExceedMaxValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE.p());
}

pub static TEST_FUNCTION_CALL_BUILTIN: rt::Global<*const i8> = rt::Global::new(c"function func(depth) {  if (depth == 2) CollectSample();  else return [0].forEach(function recurse() { func(depth - 1) });}".as_ptr());

pub unsafe fn test_builtins_in_samples() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    *TEST_FUNCTION_CALL_BUILTIN.p(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
            c"func(10);".as_ptr(),
        );
        SamplingTestHelper::construct(helper, t_2.live());
    }
    let _helper = rt::guard(helper);
    let sample = SamplingTestHelper::sample(helper);
    let _cmp = cmp_eq_impl_i32_usize(26, Sample::size(sample));
    rt::check!(_cmp, v8_fatal, c"26 == sample.size()");
    for i in 0..20i32 {
        let entry = SamplingTestHelper::find_event_entry(helper, Sample::index(sample, i as usize));
        match i % 3 {
            0 => {
                check!(
                    usize::MAX != <basic_string<i8>>::find_str(&raw const (*entry).name, c"func".as_ptr(), 0),
                    c"std::string::npos != entry->name.find(\"func\")"
                );
            }
            1 => {
                check!(
                    usize::MAX != <basic_string<i8>>::find_str(&raw const (*entry).name, c"recurse".as_ptr(), 0),
                    c"std::string::npos != entry->name.find(\"recurse\")"
                );
            }
            2 => {
                check!(
                    usize::MAX != <basic_string<i8>>::find_str(&raw const (*entry).name, c"ArrayForEach".as_ptr(), 0),
                    c"std::string::npos != entry->name.find(\"ArrayForEach\")"
                );
            }
            _ => {}
        }
    }
}

pub static REGISTER_TEST_BUILTINS_IN_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_in_samples() {
    CcTest::construct(
        REGISTER_TEST_BUILTINS_IN_SAMPLES.p(),
        Some(test_builtins_in_samples),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"BuiltinsInSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUILTINS_IN_SAMPLES.p());
}

/// The captured sample should have three pc values.
/// They should fall in the range where the compiled code resides.
/// The expected stack is:
/// bottom of stack [{anon script}, outer, inner] top of stack
///                              ^      ^       ^
/// sample.stack indices         2      1       0
pub unsafe fn test_stack_frames_consistent() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let test_script: *const i8 = c"function test_sampler_api_inner() {  CollectSample();  return 0;}function test_sampler_api_outer() {  return test_sampler_api_inner();}%NeverOptimizeFunction(test_sampler_api_inner);%NeverOptimizeFunction(test_sampler_api_outer);test_sampler_api_outer();".as_ptr();
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), test_script, rt::zeroed!(allocator<i8>));
        SamplingTestHelper::construct(helper, t.live());
    }
    let _helper = rt::guard(helper);
    let sample = SamplingTestHelper::sample(helper);
    let _cmp = cmp_eq_impl_i32_usize(3, Sample::size(sample));
    rt::check!(_cmp, v8_fatal, c"3 == sample.size()");
    let mut entry = SamplingTestHelper::find_event_entry(helper, Sample::index(sample, 0));
    check_2!(entry, c"entry");
    check!(
        usize::MAX != <basic_string<i8>>::find_str(&raw const (*entry).name, c"test_sampler_api_inner".as_ptr(), 0),
        c"std::string::npos != entry->name.find(\"test_sampler_api_inner\")"
    );
    entry = SamplingTestHelper::find_event_entry(helper, Sample::index(sample, 1));
    check_2!(entry, c"entry");
    check!(
        usize::MAX != <basic_string<i8>>::find_str(&raw const (*entry).name, c"test_sampler_api_outer".as_ptr(), 0),
        c"std::string::npos != entry->name.find(\"test_sampler_api_outer\")"
    );
}

pub static REGISTER_TEST_STACK_FRAMES_CONSISTENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_frames_consistent() {
    CcTest::construct(
        REGISTER_TEST_STACK_FRAMES_CONSISTENT.p(),
        Some(test_stack_frames_consistent),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackFramesConsistent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_FRAMES_CONSISTENT.p());
}
