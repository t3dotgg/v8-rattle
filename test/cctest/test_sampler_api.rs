// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Tests the sampling API in include/v8.h
//
// From test/cctest/test-sampler-api.cc

use crate::include::v8_callbacks::{JitCodeEvent, JitCodeEventEventType, JitCodeEventOptions};
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_unwinder::{RegisterState, SampleInfo};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::map::{MapCodeEventEntry, MapConstIteratorCodeEventEntry, eq_tree_const_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::string::{add_string, string};
use crate::lib::tree::TreeNodeCodeEventEntry;
use crate::lib::utility::{make_pair_2, pair};
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_2, check_eq_2, check_le, v8_fatal};
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run, v8_str};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample {
    pub data: array<Ptr<rt::c_void>, 255>,
    pub size: usize,
}

pub type SampleEnum = u32;
impl Sample {
    pub const FRAMES_LIMIT: SampleEnum = 255;

    #[inline]
    pub unsafe fn construct(&self) { self.m().size = Self::FRAMES_LIMIT as usize; }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<rt::c_void> { *self.data.index(index) }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn set_size(&self, size: usize) { self.m().size = size; }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<array<Ptr<rt::c_void>, 255>> { self.data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingTestHelper {
    pub sample: Sample,
    pub sample_is_taken: bool,
    pub isolate: Ptr<Isolate>,
    pub code_entries: MapCodeEventEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventEntry {
    pub name: string,
    pub code_start: Ptr<rt::c_void>,
    pub code_len: usize,
}

impl rt::Destroy for CodeEventEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEventEntry) { CodeEventEntry::destroy(&*this) }
}

impl CodeEventEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: string::new(), code_start: Ptr::null(), code_len: 0 } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { name: string::new_copy(other.name.p()), code_start: other.code_start, code_len: other.code_len }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: string::new_move(other.name.p()), code_start: other.code_start, code_len: other.code_len }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

impl SamplingTestHelper {
    #[inline]
    pub unsafe fn construct(&self, test_function: Ptr<string>) {
        self.sample.construct();
        self.m().sample_is_taken = false;
        self.m().isolate = CcTest::isolate();
        self.code_entries.construct();
        check!((*SAMPLING_TEST_HELPER_INSTANCE.p()).is_null(), c"!instance_");
        *SAMPLING_TEST_HELPER_INSTANCE.p().m() = self.p();
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let global = ObjectTemplate::make(self.isolate, Local::new());
        global.set_isolate(
            self.isolate,
            c"CollectSample".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate,
                Some(Self::collect_sample_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        rt::object!(env = LocalContext::construct_with_isolate(self.isolate, Ptr::null(), global, Local::new()));
        self.isolate.set_jit_code_event_handler(
            JitCodeEventOptions::JitCodeEventEnumExisting,
            Some(Self::jit_code_event_handler_plain),
        );
        compile_run(v8_str(test_function.c_str()));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate.set_jit_code_event_handler(JitCodeEventOptions::JitCodeEventDefault, None);
        *SAMPLING_TEST_HELPER_INSTANCE.p().m() = Ptr::null();
        self.code_entries.destroy();
    }

    #[inline]
    pub unsafe fn sample(&self) -> Ptr<Sample> { self.sample.p() }

    #[inline]
    pub unsafe fn find_event_entry(&self, address: Ptr<rt::c_void>) -> Ptr<CodeEventEntry> {
        let it = MapConstIteratorCodeEventEntry::from___value_type_tree_iterator(
            self.code_entries.upper_bound_mut::<TreeNodeCodeEventEntry>(address.p()),
        );
        if eq_tree_const_iterator(
            it,
            MapConstIteratorCodeEventEntry::from___value_type_tree_iterator(self.code_entries.begin_mut()),
        ) {
            return Ptr::null();
        }
        let entry = it.dec().arrow().second.p();
        let code_end = entry.code_start.cast::<u8>().add(entry.code_len).cast::<rt::c_void>();
        if address < code_end { entry } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn collect_sample(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        (*SAMPLING_TEST_HELPER_INSTANCE.p()).do_collect_sample();
    }

    pub unsafe fn collect_sample_plain(p0: *const FunctionCallbackInfo<Value>) { Self::collect_sample(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn jit_code_event_handler(event: Ptr<JitCodeEvent>) {
        (*SAMPLING_TEST_HELPER_INSTANCE.p()).do_jit_code_event_handler(event);
    }

    pub unsafe fn jit_code_event_handler_plain(p0: *const JitCodeEvent) { Self::jit_code_event_handler(Ptr::new(p0)) }

    /// The JavaScript calls this function when on full stack depth.
    #[inline]
    pub unsafe fn do_collect_sample(&self) {
        rt::object!(state = RegisterState::construct());
        state.m().pc = Ptr::null();
        state.m().fp = state.cast();
        state.m().sp = state.cast();
        let mut info = rt::room!(SampleInfo);
        self.isolate.get_stack_sample(state, self.sample.data().data_mut(), self.sample.size(), info.p());
        let frames_count = info.frames_count;
        check_le!(frames_count, self.sample.size(), c"frames_count <= sample_.size()");
        self.sample.set_size(frames_count);
        self.m().sample_is_taken = true;
    }

    #[inline]
    pub unsafe fn do_jit_code_event_handler(&self, event: Ptr<JitCodeEvent>) {
        if self.sample_is_taken {
            return;
        }
        match event.type_ {
            JitCodeEventEventType::CODE_ADDED => {
                rt::scoped!(CodeEventEntry, entry = CodeEventEntry::new());
                entry.name.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        event.name().str_,
                        event.name().len,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                entry.code_start = event.code_start;
                entry.code_len = event.code_len;
                rt::object!(
                    pair<Ptr<rt::c_void>, CodeEventEntry>,
                    t = make_pair_2::<
                        Ptr<Ptr<rt::c_void>>,
                        Ptr<CodeEventEntry>,
                        Ptr<rt::c_void>,
                        CodeEventEntry,
                        Ptr<rt::c_void>,
                    >(entry.code_start, entry.p())
                );
                self.code_entries.insert_pair(t);
            }
            JitCodeEventEventType::CODE_MOVED => {
                let it = self.code_entries.find_mut(event.code_start.p());
                check!(ne(it, self.code_entries.end_mut()), c"it != code_entries_.end()");
                self.code_entries.erase_tree_iterator(it);
                rt::scoped!(CodeEventEntry, entry = CodeEventEntry::new());
                entry.name.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        event.name().str_,
                        event.name().len,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                entry.code_start = *event.new_code_start();
                entry.code_len = event.code_len;
                rt::object!(
                    pair<Ptr<rt::c_void>, CodeEventEntry>,
                    t = make_pair_2::<
                        Ptr<Ptr<rt::c_void>>,
                        Ptr<CodeEventEntry>,
                        Ptr<rt::c_void>,
                        CodeEventEntry,
                        Ptr<rt::c_void>,
                    >(entry.code_start, entry.p())
                );
                self.code_entries.insert_pair(t);
            }
            JitCodeEventEventType::CODE_REMOVED => {
                self.code_entries.erase_value_2(event.code_start.p());
            }
            _ => {}
        }
    }
}

impl rt::Destroy for SamplingTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingTestHelper) { SamplingTestHelper::destroy(&*this) }
}

rt::forward!(CodeEventEntry as NewWithZone<Ptr<CodeEventEntry>, false, (), (), (), false>: new(other: Ptr<CodeEventEntry>) -> Self = Self::new_copy);

pub static SAMPLING_TEST_HELPER_INSTANCE: rt::Global<Ptr<SamplingTestHelper>> = rt::Global::zeroed();

/// A JavaScript function which takes stack depth
/// (minimum value 2) as an argument.
/// When at the bottom of the recursion,
/// the JavaScript code calls into C++ test code,
/// waiting for the sampler to take a sample.
pub static TEST_FUNCTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function func(depth) {  if (depth == 2) CollectSample();  else return func(depth - 1);}".as_ptr(),
));

pub unsafe fn test_stack_depth_is_consistent() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::scoped!(string, t = string::with_value(*TEST_FUNCTION.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c"func(8);".p()));
        helper.construct(t_2);
    }
    let _helper = rt::guard(helper);
    check_eq_2!(8, helper.sample().size(), c"8 == helper.sample().size()");
}

pub static REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_depth_is_consistent() {
    REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT.p().construct(
        Some(test_stack_depth_is_consistent),
        c"../../test/cctest/test-sampler-api.cc".p(),
        c"StackDepthIsConsistent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_DEPTH_IS_CONSISTENT.p());
}

pub unsafe fn test_stack_depth_does_not_exceed_max_value() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::scoped!(string, t = string::with_value(*TEST_FUNCTION.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c"func(300);".p()));
        helper.construct(t_2);
    }
    let _helper = rt::guard(helper);
    let _cmp = Sample::FRAMES_LIMIT as usize == helper.sample().size();
    rt::check!(_cmp, v8_fatal, c"Sample::kFramesLimit == helper.sample().size()");
}

pub static REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_depth_does_not_exceed_max_value() {
    REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE.p().construct(
        Some(test_stack_depth_does_not_exceed_max_value),
        c"../../test/cctest/test-sampler-api.cc".p(),
        c"StackDepthDoesNotExceedMaxValue".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_DEPTH_DOES_NOT_EXCEED_MAX_VALUE.p());
}

pub static TEST_FUNCTION_CALL_BUILTIN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function func(depth) {  if (depth == 2) CollectSample();  else return [0].forEach(function recurse() { func(depth - 1) });}".as_ptr()));

pub unsafe fn test_builtins_in_samples() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::scoped!(string, t = string::with_value(*TEST_FUNCTION_CALL_BUILTIN.p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c"func(10);".p()));
        helper.construct(t_2);
    }
    let _helper = rt::guard(helper);
    let sample = helper.sample();
    check_eq_2!(26, sample.size(), c"26 == sample.size()");
    for i in 0..20i32 {
        let entry = helper.find_event_entry(sample.index(i as usize));
        match i % 3 {
            0 => {
                check!(
                    usize::MAX != entry.name.find_str(c"func".p(), 0),
                    c"std::string::npos != entry->name.find(\"func\")"
                );
            }
            1 => {
                check!(
                    usize::MAX != entry.name.find_str(c"recurse".p(), 0),
                    c"std::string::npos != entry->name.find(\"recurse\")"
                );
            }
            2 => {
                check!(
                    usize::MAX != entry.name.find_str(c"ArrayForEach".p(), 0),
                    c"std::string::npos != entry->name.find(\"ArrayForEach\")"
                );
            }
            _ => {}
        }
    }
}

pub static REGISTER_TEST_BUILTINS_IN_SAMPLES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_in_samples() {
    REGISTER_TEST_BUILTINS_IN_SAMPLES.p().construct(
        Some(test_builtins_in_samples),
        c"../../test/cctest/test-sampler-api.cc".p(),
        c"BuiltinsInSamples".p(),
        true,
        true,
        Ptr::null(),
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
    V8_FLAGS.allow_natives_syntax.set(true);
    let test_script = c"function test_sampler_api_inner() {  CollectSample();  return 0;}function test_sampler_api_outer() {  return test_sampler_api_inner();}%NeverOptimizeFunction(test_sampler_api_inner);%NeverOptimizeFunction(test_sampler_api_outer);test_sampler_api_outer();".p();
    rt::object!(
        helper = SamplingTestHelper::construct(Ptr::to(
            &mut rt::scoped(string::with_value(test_script, rt::zeroed!(allocator<i8>))).0
        ))
    );
    let sample = helper.sample();
    check_eq_2!(3, sample.size(), c"3 == sample.size()");
    let mut entry = helper.find_event_entry(sample.index(0));
    check_2!(entry, c"entry");
    check!(
        usize::MAX != entry.name.find_str(c"test_sampler_api_inner".p(), 0),
        c"std::string::npos != entry->name.find(\"test_sampler_api_inner\")"
    );
    entry = helper.find_event_entry(sample.index(1));
    check_2!(entry, c"entry");
    check!(
        usize::MAX != entry.name.find_str(c"test_sampler_api_outer".p(), 0),
        c"std::string::npos != entry->name.find(\"test_sampler_api_outer\")"
    );
}

pub static REGISTER_TEST_STACK_FRAMES_CONSISTENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_stack_frames_consistent() {
    REGISTER_TEST_STACK_FRAMES_CONSISTENT.p().construct(
        Some(test_stack_frames_consistent),
        c"../../test/cctest/test-sampler-api.cc".p(),
        c"StackFramesConsistent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STACK_FRAMES_CONSISTENT.p());
}
