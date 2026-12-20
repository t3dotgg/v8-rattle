// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Tests the sampling API in include/v8.h
//
// From test/cctest/test-sampler-api.cc

use crate::include::v8_callbacks::{JitCodeEvent, kJitCodeEventDefault, kJitCodeEventEnumExisting};
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_unwinder::{RegisterState, SampleInfo};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__tree_const_iterator_b927, __tree_node_5fd7};
use crate::lib::__utility::pair::pair;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, map_const_void_ptr_CodeEventEntry};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::test_::cctest::cctest::{CcTest, CompileRun_Local_String_, LocalContext, v8_str};
use crate::test_::cctest::copies::lib::__utility::pair::make_pair_void_ptr_ref_CodeEventEntry_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sample {
    pub data_: __Cr_array_b7f31<*mut rt::c_void, 255>,
    pub size_: usize,
}

pub type Sample_Enum = u32;
impl Sample {
    pub const kFramesLimit: Sample_Enum = 255;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = Self::kFramesLimit as usize; }

    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const rt::c_void {
        *__Cr_array_b7f31::<*mut rt::c_void, 255>::op_index_const(&raw const (*this).data_, index)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size_ = size; }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut __Cr_array_b7f31<*mut rt::c_void, 255> { &raw mut (*this).data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingTestHelper {
    pub sample_: Sample,
    pub sample_is_taken_: bool,
    pub isolate_: *mut Isolate,
    pub code_entries_: map_const_void_ptr_CodeEventEntry,
}

impl rt::Destroy for SamplingTestHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingTestHelper) { SamplingTestHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingTestHelper_CodeEventEntry {
    pub name: basic_string<i8>,
    pub code_start: *const rt::c_void,
    pub code_len: usize,
}

impl rt::Destroy for SamplingTestHelper_CodeEventEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingTestHelper_CodeEventEntry) { SamplingTestHelper_CodeEventEntry::dtor(this) }
}

impl SamplingTestHelper_CodeEventEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn local_ctor_CodeEventEntry_ref_d34c7(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, &raw const (*p1).name);
        (*this).code_start = (*p1).code_start;
        (*this).code_len = (*p1).code_len;
    }

    #[inline]
    pub unsafe fn local_ctor_CodeEventEntry_ref_83366(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).code_start = (*p1).code_start;
        (*this).code_len = (*p1).code_len;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }
}

impl SamplingTestHelper {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test_function: *const basic_string<i8>) {
        Sample::ctor(&raw mut (*this).sample_);
        (*this).sample_is_taken_ = false;
        (*this).isolate_ = CcTest::isolate();
        map_const_void_ptr_CodeEventEntry::ctor(&raw mut (*this).code_entries_);
        rt::check!((*SamplingTestHelper_instance_.p()).is_null(), V8_Fatal, c"!instance_");
        *SamplingTestHelper_instance_.p() = this;
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let global = ObjectTemplate::New((*this).isolate_, Local::<FunctionTemplate>::new());
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            (*this).isolate_,
            c"CollectSample".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                (*this).isolate_,
                Some(Self::CollectSample),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        rt::local!(env, LocalContext);
        LocalContext::ctor_Isolate_ptr(
            env,
            (*this).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            global,
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        Isolate::SetJitCodeEventHandler((*this).isolate_, kJitCodeEventEnumExisting, Some(Self::JitCodeEventHandler));
        CompileRun_Local_String_(v8_str(<basic_string<i8>>::__Cr_c_str_const_e0295(test_function)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetJitCodeEventHandler((*this).isolate_, kJitCodeEventDefault, None);
        *SamplingTestHelper_instance_.p() = std::ptr::null_mut::<Self>();
        map_const_void_ptr_CodeEventEntry::__Cr_dtor_84f23(&raw mut (*this).code_entries_);
    }

    #[inline]
    pub unsafe fn sample(this: *mut Self) -> *mut Sample { &raw mut (*this).sample_ }

    #[inline]
    pub unsafe fn FindEventEntry(
        this: *mut Self,
        address: *const rt::c_void,
    ) -> *const SamplingTestHelper_CodeEventEntry {
        let mut it = __map_const_iterator::<__tree_const_iterator_b927>::__Cr_new_T_d1179(
            map_const_void_ptr_CodeEventEntry::upper_bound_void_ptr_ref(
                &raw mut (*this).code_entries_,
                &raw const address,
            ),
        );
        if __Cr_op_eq_T_T_70eaf::<*const rt::c_void, SamplingTestHelper_CodeEventEntry, __tree_node_5fd7>(
            it,
            __map_const_iterator::<__tree_const_iterator_b927>::__Cr_new_T_d1179(
                map_const_void_ptr_CodeEventEntry::begin::<__tree_node_5fd7>(&raw mut (*this).code_entries_),
            ),
        ) {
            return std::ptr::null::<SamplingTestHelper_CodeEventEntry>();
        }
        let entry = &raw const (*__map_const_iterator::<__tree_const_iterator_b927>::__Cr_op_arrow_const_d574b(
            __map_const_iterator::<__tree_const_iterator_b927>::op_dec(&raw mut it),
        ))
        .second;
        let code_end = ((*entry).code_start as *const u8).add((*entry).code_len) as *const rt::c_void;
        if address < code_end { entry } else { std::ptr::null::<SamplingTestHelper_CodeEventEntry>() }
    }

    #[inline]
    pub unsafe fn CollectSample(info: *const FunctionCallbackInfo<Value>) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        Self::DoCollectSample(*SamplingTestHelper_instance_.p());
    }

    #[inline]
    pub unsafe fn JitCodeEventHandler(event: *const JitCodeEvent) {
        Self::DoJitCodeEventHandler(*SamplingTestHelper_instance_.p(), event);
    }

    /// The JavaScript calls this function when on full stack depth.
    #[inline]
    pub unsafe fn DoCollectSample(this: *mut Self) {
        rt::local!(state, RegisterState);
        RegisterState::ctor(state);
        let _state = rt::guard(state);
        (*state).pc = std::ptr::null_mut::<rt::c_void>();
        (*state).fp = state as *mut rt::c_void;
        (*state).sp = state as *mut rt::c_void;
        let mut info = rt::room!(SampleInfo);
        Isolate::GetStackSample(
            (*this).isolate_,
            state,
            __Cr_array_b7f31::<*mut rt::c_void, 255>::data(Sample::data(&raw mut (*this).sample_)),
            Sample::size(&raw const (*this).sample_),
            &raw mut info,
        );
        let frames_count = info.frames_count;
        let _cmp = CmpLEImpl_usize_usize(frames_count, Sample::size(&raw const (*this).sample_));
        rt::check!(_cmp, V8_Fatal, c"frames_count <= sample_.size()");
        Sample::set_size(&raw mut (*this).sample_, frames_count);
        (*this).sample_is_taken_ = true;
    }

    #[inline]
    pub unsafe fn DoJitCodeEventHandler(this: *mut Self, event: *const JitCodeEvent) {
        if (*this).sample_is_taken_ {
            return;
        }
        match (*event).type_ {
            JitCodeEvent::CODE_ADDED => {
                rt::local!(entry, SamplingTestHelper_CodeEventEntry);
                SamplingTestHelper_CodeEventEntry::ctor(entry);
                let _entry = rt::guard(entry);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_i8_ptr(
                        t_1.p(),
                        (*(*event).name()).str_,
                        (*(*event).name()).len,
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*entry).name, t_1.live());
                }
                (*entry).code_start = (*event).code_start;
                (*entry).code_len = (*event).code_len;
                {
                    rt::temp!(t_2, pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>);
                    make_pair_void_ptr_ref_CodeEventEntry_ref(t_2.p(), (*entry).code_start, entry);
                    map_const_void_ptr_CodeEventEntry::insert_44dd(&raw mut (*this).code_entries_, t_2.live());
                }
            }
            JitCodeEvent::CODE_MOVED => {
                let it = map_const_void_ptr_CodeEventEntry::find_void_ptr_ref(
                    &raw mut (*this).code_entries_,
                    &raw const (*event).code_start as *const *const rt::c_void,
                );
                rt::check!(
                    __Cr_op_ne_T_T_c0603::<*const rt::c_void, SamplingTestHelper_CodeEventEntry, __tree_node_5fd7>(
                        it,
                        map_const_void_ptr_CodeEventEntry::end::<__tree_node_5fd7>(&raw mut (*this).code_entries_)
                    ),
                    V8_Fatal,
                    c"it != code_entries_.end()"
                );
                map_const_void_ptr_CodeEventEntry::erase___map_iterator_da0a(&raw mut (*this).code_entries_, it);
                rt::local!(entry, SamplingTestHelper_CodeEventEntry);
                SamplingTestHelper_CodeEventEntry::ctor(entry);
                let _entry_2 = rt::guard(entry);
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_i8_ptr(
                        t_3.p(),
                        (*(*event).name()).str_,
                        (*(*event).name()).len,
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*entry).name, t_3.live());
                }
                (*entry).code_start = *(*event).new_code_start();
                (*entry).code_len = (*event).code_len;
                {
                    rt::temp!(t_4, pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>);
                    make_pair_void_ptr_ref_CodeEventEntry_ref(t_4.p(), (*entry).code_start, entry);
                    map_const_void_ptr_CodeEventEntry::insert_44dd(&raw mut (*this).code_entries_, t_4.live());
                }
            }
            JitCodeEvent::CODE_REMOVED => {
                map_const_void_ptr_CodeEventEntry::erase_void_ptr_ref(
                    &raw mut (*this).code_entries_,
                    &raw const (*event).code_start as *const *const rt::c_void,
                );
            }
            _ => {}
        }
    }
}

pub static SamplingTestHelper_instance_: rt::Global<*mut SamplingTestHelper> = rt::Global::zeroed();

/// A JavaScript function which takes stack depth
/// (minimum value 2) as an argument.
/// When at the bottom of the recursion,
/// the JavaScript code calls into C++ test code,
/// waiting for the sampler to take a sample.
pub static test_function_: rt::Global<*const i8> = rt::Global::new(
    c"function func(depth) {  if (depth == 2) CollectSample();  else return func(depth - 1);}".as_ptr(),
);

pub unsafe fn TestStackDepthIsConsistent() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), *test_function_.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            c"func(8);".as_ptr(),
        );
        SamplingTestHelper::ctor(helper, t_1.live());
    }
    let _helper = rt::guard(helper);
    let _cmp = CmpEQImpl_i32_usize(8, Sample::size(SamplingTestHelper::sample(helper)));
    rt::check!(_cmp, V8_Fatal, c"8 == helper.sample().size()");
}

pub static register_test_StackDepthIsConsistent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StackDepthIsConsistent() {
    CcTest::ctor(
        register_test_StackDepthIsConsistent.p(),
        Some(TestStackDepthIsConsistent),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackDepthIsConsistent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StackDepthIsConsistent.p());
}

pub unsafe fn TestStackDepthDoesNotExceedMaxValue() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), *test_function_.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            c"func(300);".as_ptr(),
        );
        SamplingTestHelper::ctor(helper, t_1.live());
    }
    let _helper = rt::guard(helper);
    let _cmp = CmpEQImpl_usize(Sample::kFramesLimit, Sample::size(SamplingTestHelper::sample(helper)));
    rt::check!(_cmp, V8_Fatal, c"Sample::kFramesLimit == helper.sample().size()");
}

pub static register_test_StackDepthDoesNotExceedMaxValue: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StackDepthDoesNotExceedMaxValue() {
    CcTest::ctor(
        register_test_StackDepthDoesNotExceedMaxValue.p(),
        Some(TestStackDepthDoesNotExceedMaxValue),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackDepthDoesNotExceedMaxValue".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StackDepthDoesNotExceedMaxValue.p());
}

pub static test_function_call_builtin: rt::Global<*const i8> = rt::Global::new(c"function func(depth) {  if (depth == 2) CollectSample();  else return [0].forEach(function recurse() { func(depth - 1) });}".as_ptr());

pub unsafe fn TestBuiltinsInSamples() {
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), *test_function_call_builtin.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            c"func(10);".as_ptr(),
        );
        SamplingTestHelper::ctor(helper, t_1.live());
    }
    let _helper = rt::guard(helper);
    let sample = SamplingTestHelper::sample(helper);
    let _cmp = CmpEQImpl_i32_usize(26, Sample::size(sample));
    rt::check!(_cmp, V8_Fatal, c"26 == sample.size()");
    for i in 0..20i32 {
        let entry = SamplingTestHelper::FindEventEntry(helper, Sample::op_index(sample, i as usize));
        match i % 3 {
            0 => {
                rt::check!(
                    usize::MAX
                        != <basic_string<i8>>::find_i8_ptr_usize_const(&raw const (*entry).name, c"func".as_ptr(), 0),
                    V8_Fatal,
                    c"std::string::npos != entry->name.find(\"func\")"
                );
            }
            1 => {
                rt::check!(
                    usize::MAX
                        != <basic_string<i8>>::find_i8_ptr_usize_const(
                            &raw const (*entry).name,
                            c"recurse".as_ptr(),
                            0
                        ),
                    V8_Fatal,
                    c"std::string::npos != entry->name.find(\"recurse\")"
                );
            }
            2 => {
                rt::check!(
                    usize::MAX
                        != <basic_string<i8>>::find_i8_ptr_usize_const(
                            &raw const (*entry).name,
                            c"ArrayForEach".as_ptr(),
                            0
                        ),
                    V8_Fatal,
                    c"std::string::npos != entry->name.find(\"ArrayForEach\")"
                );
            }
            _ => {}
        }
    }
}

pub static register_test_BuiltinsInSamples: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuiltinsInSamples() {
    CcTest::ctor(
        register_test_BuiltinsInSamples.p(),
        Some(TestBuiltinsInSamples),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"BuiltinsInSamples".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_BuiltinsInSamples.p());
}

/// The captured sample should have three pc values.
/// They should fall in the range where the compiled code resides.
/// The expected stack is:
/// bottom of stack [{anon script}, outer, inner] top of stack
///                              ^      ^       ^
/// sample.stack indices         2      1       0
pub unsafe fn TestStackFramesConsistent() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let test_script: *const i8 = c"function test_sampler_api_inner() {  CollectSample();  return 0;}function test_sampler_api_outer() {  return test_sampler_api_inner();}%NeverOptimizeFunction(test_sampler_api_inner);%NeverOptimizeFunction(test_sampler_api_outer);test_sampler_api_outer();".as_ptr();
    rt::local!(helper, SamplingTestHelper);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), test_script, rt::zeroed!(allocator<i8>));
        SamplingTestHelper::ctor(helper, t_1.live());
    }
    let _helper = rt::guard(helper);
    let sample = SamplingTestHelper::sample(helper);
    let _cmp = CmpEQImpl_i32_usize(3, Sample::size(sample));
    rt::check!(_cmp, V8_Fatal, c"3 == sample.size()");
    let mut entry = SamplingTestHelper::FindEventEntry(helper, Sample::op_index(sample, 0));
    rt::check!(!entry.is_null(), V8_Fatal, c"entry");
    rt::check!(
        usize::MAX
            != <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*entry).name,
                c"test_sampler_api_inner".as_ptr(),
                0
            ),
        V8_Fatal,
        c"std::string::npos != entry->name.find(\"test_sampler_api_inner\")"
    );
    entry = SamplingTestHelper::FindEventEntry(helper, Sample::op_index(sample, 1));
    rt::check!(!entry.is_null(), V8_Fatal, c"entry");
    rt::check!(
        usize::MAX
            != <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*entry).name,
                c"test_sampler_api_outer".as_ptr(),
                0
            ),
        V8_Fatal,
        c"std::string::npos != entry->name.find(\"test_sampler_api_outer\")"
    );
}

pub static register_test_StackFramesConsistent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StackFramesConsistent() {
    CcTest::ctor(
        register_test_StackFramesConsistent.p(),
        Some(TestStackFramesConsistent),
        c"../../test/cctest/test-sampler-api.cc".as_ptr(),
        c"StackFramesConsistent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StackFramesConsistent.p());
}
