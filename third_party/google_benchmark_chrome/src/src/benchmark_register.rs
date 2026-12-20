// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/benchmark_register.cc, third_party/google_benchmark_chrome/src/src/benchmark_register.h

use crate::lib::algorithm::{for_each, reverse};
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_2, end_2};
use crate::lib::memory::{UniquePtrBenchmark, UniquePtrThreadRunnerBase, allocator};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::string::{basic_string, eq_str};
use crate::lib::vector::{
    VectorBenchmark, VectorBenchmarkInstance, VectorElementOfImplCorpusTypeAllocator, VectorF64Allocator,
    VectorI32Allocator, VectorIsizeAllocator, VectorIsizePairAllocator, VectorIsizeVectorAllocator, VectorStatistics,
    VectorStringAllocator,
};
use crate::src::builtins::builtins_array_gen::Call;
use crate::test_::benchmarks::cpp::copies::lib::numeric::accumulate_isize;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    BENCHMARK_VTABLE, Benchmark, FunctionBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, StatisticUnit,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::get_default_time_unit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8_array};
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Mutex, MutexLock};
use crate::third_party::google_benchmark_chrome::src::src::re::Regex;
use crate::third_party::google_benchmark_chrome::src::src::statistics::{
    statistics_cv, statistics_mean, statistics_median, statistics_std_dev,
};

/// Append the powers of 'mult' in the closed interval [lo, hi].
/// Returns iterator to the start of the inserted range.
pub unsafe fn add_powers_i32(dst: *mut VectorI32Allocator, lo: i32, hi: i32, mult: i32) -> __wrap_iter<*mut i32> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = VectorI32Allocator::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: i32 = 1;
    while i <= hi {
        if i >= lo {
            VectorI32Allocator::push_back(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_I32, mult) {
            break;
        }
        i = i.wrapping_mul(mult);
    }
    VectorI32Allocator::begin(dst).add(start_offset as i32 as isize)
}

pub unsafe fn add_powers_isize(
    dst: *mut VectorIsizeAllocator,
    lo: isize,
    hi: isize,
    mult: i32,
) -> __wrap_iter<*mut isize> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = VectorIsizeAllocator::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: isize = 1;
    while i <= hi {
        if i >= lo {
            VectorIsizeAllocator::push_back(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_ISIZE, mult as isize) {
            break;
        }
        i = i.wrapping_mul(mult as isize);
    }
    VectorIsizeAllocator::begin(dst).add(start_offset as i32 as isize)
}

pub const ADD_POWERS_KMAX_I32: i32 = i32::MAX;

pub const ADD_POWERS_KMAX_ISIZE: isize = isize::MAX;

pub unsafe fn add_negated_powers_i32(dst: *mut VectorI32Allocator, lo: i32, hi: i32, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = add_powers_i32(dst, hi_complement, lo_complement, mult);
    for_each::<__wrap_iter<*mut i32>, AddNegatedPowersClosure<i32>>(
        it,
        VectorI32Allocator::end(dst),
        AddNegatedPowersClosure::<i32> { _empty: 0, _of: std::marker::PhantomData },
    );
    reverse::<__wrap_iter<*mut i32>, 0>(it, VectorI32Allocator::end(dst));
}

pub unsafe fn add_negated_powers_isize(dst: *mut VectorIsizeAllocator, lo: isize, hi: isize, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = add_powers_isize(dst, hi_complement, lo_complement, mult);
    for_each::<__wrap_iter<*mut isize>, AddNegatedPowersClosure<isize>>(
        it,
        VectorIsizeAllocator::end(dst),
        AddNegatedPowersClosure::<isize> { _empty: 0, _of: std::marker::PhantomData },
    );
    reverse::<__wrap_iter<*mut isize>, 0>(it, VectorIsizeAllocator::end(dst));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNegatedPowersClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl AddNegatedPowersClosure<i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut i32) { *t = (*t).wrapping_mul(-1); }
}

impl AddNegatedPowersClosure<isize> {
    #[inline]
    pub unsafe fn call(this: *const Self, t: *mut isize) { *t = (*t).wrapping_mul(-1); }
}

impl Call<*mut i32, ()> for AddNegatedPowersClosure<i32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut i32) { AddNegatedPowersClosure::<i32>::call(this, t) }
}

impl Call<*mut isize, ()> for AddNegatedPowersClosure<isize> {
    #[inline(always)]
    unsafe fn call(this: *const Self, t: *mut isize) { AddNegatedPowersClosure::<isize>::call(this, t) }
}

pub unsafe fn add_range_i32(dst: *mut VectorI32Allocator, lo: i32, hi: i32, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    VectorI32Allocator::push_back(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        VectorI32Allocator::push_back(dst, hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        add_negated_powers_i32(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        VectorI32Allocator::push_back_move_move(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_i32(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *VectorI32Allocator::back(dst) {
        VectorI32Allocator::push_back(dst, hi);
    }
}

pub unsafe fn add_range_isize(dst: *mut VectorIsizeAllocator, lo: isize, hi: isize, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    VectorIsizeAllocator::push_back(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        VectorIsizeAllocator::push_back(dst, hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        add_negated_powers_isize(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        VectorIsizeAllocator::push_back_move_move(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_isize(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *VectorIsizeAllocator::back(dst) {
        VectorIsizeAllocator::push_back(dst, hi);
    }
}

/// For non-dense Range, intermediate values are powers of RANGE_MULTIPLIER.
pub const RANGE_MULTIPLIER: i32 = 8;

/// The size of a benchmark family determines is the number of inputs to repeat
/// the benchmark on. If this is "large" then warn the user during configuration.
pub const MAX_FAMILY_SIZE: usize = 100;

pub static DISABLED_PREFIX: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"DISABLED_"));

// =============================================================================//
//                         BenchmarkFamilies
// =============================================================================//

/// Class for managing registered benchmarks.  Note that each registered
/// benchmark identifies a family of related benchmarks to run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkFamilies {
    pub families: VectorBenchmark,
    pub mutex: Mutex,
}

impl BenchmarkFamilies {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorBenchmark::destroy_2(&raw mut (*this).families); }

    #[inline]
    pub unsafe fn new() -> Self { Self { families: VectorBenchmark::new(), mutex: Mutex::new() } }
}

impl rt::Destroy for BenchmarkFamilies {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkFamilies) { BenchmarkFamilies::destroy(this) }
}

impl BenchmarkFamilies {
    pub unsafe fn get_instance() -> *mut Self {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            *GET_INSTANCE_INSTANCE.p() = Self::new();
            rt::at_exit!(GET_INSTANCE_INSTANCE.p());
            GET_INSTANCE_INSTANCE_GUARD.end();
        }
        GET_INSTANCE_INSTANCE.p()
    }
}

pub static GET_INSTANCE_INSTANCE: rt::Global<BenchmarkFamilies> = rt::Global::zeroed();

pub static GET_INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BenchmarkFamilies {
    /// Registers a benchmark family and returns the index assigned to it.
    pub unsafe fn add_benchmark(this: *mut Self, mut family: UniquePtrBenchmark) -> usize {
        let _family = rt::guard(&raw mut family);
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex));
        let index = VectorBenchmark::size(&raw const (*this).families);
        VectorBenchmark::push_back_move(&raw mut (*this).families, &raw mut family);
        index
    }

    /// Clear all registered benchmark families.
    pub unsafe fn clear_benchmarks(this: *mut Self) {
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex));
        VectorBenchmark::clear_2(&raw mut (*this).families);
        VectorBenchmark::shrink_to_fit(&raw mut (*this).families);
    }

    /// Extract the list of benchmark instances that match the specified
    /// regular expression.
    pub unsafe fn find_benchmarks(
        this: *mut Self,
        spec_: *mut basic_string<i8>,
        benchmarks: *mut VectorBenchmarkInstance,
        err_stream: *mut basic_ostream,
    ) -> bool {
        get_null_log_instance();
        let err = err_stream;
        // Make regular expression out of command-line flag
        rt::object!(basic_string<i8>, error_msg = <basic_string<i8>>::construct());
        rt::object!(re = Regex::construct());
        let mut is_negative_filter = false;
        if *<basic_string<i8>>::index_mut(spec_, 0) as u8 == b'-' {
            <basic_string<i8>>::replace_s(spec_, 0, 1, rt::EMPTY.as_ptr());
            is_negative_filter = true;
        }
        if !Regex::init(re, spec_, error_msg) {
            print_i8(
                print_string(print_str(err, c"Could not compile benchmark re: ".as_ptr()), error_msg),
                b'\n' as i8,
            );
            return false;
        }
        // Special list of thread counts to use when none are specified
        rt::object!(
            one_thread = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[1i32] as *const [i32; 1] as *const i32,
                __size: 1
            })
        );
        let mut next_family_index: i32 = 0;
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex));
        for family in rt::each(
            VectorBenchmark::begin(&raw mut (*this).families).__i,
            VectorBenchmark::end(&raw mut (*this).families).__i,
        ) {
            let family_index = next_family_index;
            let mut per_family_instance_index: i32 = 0;
            // Family was deleted or benchmark doesn't match
            if !(*family).to_bool() {
                continue;
            }
            if Benchmark::args_cnt((*family).arrow()) == -1 {
                Benchmark::args((*family).arrow(), &rt::scoped(VectorIsizeAllocator::new()).0);
            }
            let thread_counts: *const VectorI32Allocator =
                if VectorI32Allocator::empty(&raw const (*(*family).arrow()).thread_counts) {
                    one_thread
                } else {
                    &raw const (*(*family).arrow()).thread_counts
                };
            let family_size = VectorIsizeVectorAllocator::size(&raw const (*(*family).arrow()).args)
                .wrapping_mul(VectorI32Allocator::size(thread_counts));
            // The benchmark will be run at least 'family_size' different inputs.
            // If 'family_size' is very large warn the user.
            if family_size > MAX_FAMILY_SIZE {
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            print_string(
                                print_str(err, c"The number of inputs is very large. ".as_ptr()),
                                &raw const (*(*family).arrow()).name,
                            ),
                            c" will be repeated at least ".as_ptr(),
                        ),
                        family_size,
                    ),
                    c" times.\n".as_ptr(),
                );
            }
            // reserve in the special case the regex ".", since we know the final
            // family size.  this doesn't take into account any disabled benchmarks
            // so worst case we reserve more than we need.
            if eq_str(spec_, c".".as_ptr()) {
                VectorBenchmarkInstance::reserve_2(
                    benchmarks,
                    VectorBenchmarkInstance::size(benchmarks).wrapping_add(family_size),
                );
            }
            let range = &raw mut (*(*family).arrow()).args;
            for args in
                rt::each(VectorIsizeVectorAllocator::begin(range).__i, VectorIsizeVectorAllocator::end(range).__i)
            {
                for num_threads in rt::values(
                    VectorI32Allocator::begin_const(thread_counts).__i,
                    VectorI32Allocator::end_const(thread_counts).__i,
                ) {
                    rt::object!(
                        instance = BenchmarkInstance::construct(
                            (*family).get(),
                            family_index,
                            per_family_instance_index,
                            args,
                            num_threads
                        )
                    );
                    rt::object!(basic_string<i8>, full_name = BenchmarkName::str(BenchmarkInstance::name(instance)));
                    if <basic_string<i8>>::rfind_str(full_name, DISABLED_PREFIX.p() as *const i8, 0) != 0
                        && ((Regex::match_(re, full_name) && !is_negative_filter)
                            || (!Regex::match_(re, full_name) && is_negative_filter))
                    {
                        VectorBenchmarkInstance::push_back_move_move_3(benchmarks, instance);
                        per_family_instance_index = per_family_instance_index.wrapping_add(1);
                        // Only bump the next family index once we've established that
                        // at least one instance of this family will be run.
                        if next_family_index == family_index {
                            next_family_index = next_family_index.wrapping_add(1);
                        }
                    }
                }
            }
        }
        true
    }
}

pub unsafe fn register_benchmark_internal(mut bench: UniquePtrBenchmark) -> *mut Benchmark {
    let _bench = rt::guard(&raw mut bench);
    let bench_ptr = bench.get();
    let families = BenchmarkFamilies::get_instance();
    BenchmarkFamilies::add_benchmark(families, UniquePtrBenchmark::new_move(&raw mut bench));
    bench_ptr
}

/// FIXME: This function is a hack so that benchmark.cc can access
/// `BenchmarkFamilies`
pub unsafe fn find_benchmarks_internal(
    re: *const basic_string<i8>,
    benchmarks: *mut VectorBenchmarkInstance,
    err: *mut basic_ostream,
) -> bool {
    rt::temp!(t, basic_string<i8>);
    BenchmarkFamilies::find_benchmarks(
        BenchmarkFamilies::get_instance(),
        {
            <basic_string<i8>>::construct_copy(t.p(), re);
            t.live()
        },
        benchmarks,
        err,
    )
}

impl Benchmark {
    // =============================================================================//
    //                               Benchmark
    // =============================================================================//

    pub unsafe fn construct(this: *mut Self, name: *const basic_string<i8>) {
        (*this).vptr = &raw const BENCHMARK_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);
        (*this).aggregation_report_mode = AggregationReportMode::ARM_Unspecified;
        (*this).arg_names = VectorStringAllocator::new();
        (*this).args = VectorIsizeVectorAllocator::new();
        (*this).time_unit = get_default_time_unit();
        (*this).use_default_time_unit = true;
        (*this).range_multiplier = RANGE_MULTIPLIER;
        (*this).min_time = 0.0;
        (*this).min_warmup_time = 0.0;
        (*this).iterations = 0;
        (*this).repetitions = 0;
        (*this).measure_process_cpu_time = false;
        (*this).use_real_time = false;
        (*this).use_manual_time = false;
        (*this).complexity = BigO::oNone;
        (*this).complexity_lambda = None;
        (*this).statistics = VectorStatistics::new();
        (*this).thread_counts = VectorI32Allocator::new();
        (*this).setup = function::<*const __policy_storage, *const State>::new();
        (*this).teardown = function::<*const __policy_storage, *const State>::new();
        (*this).threadrunner = function_3::<i32, UniquePtrThreadRunnerBase>::new();
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"mean".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::compute_statistics(this, t.live(), Some(statistics_mean), StatisticUnit::Time);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"median".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::compute_statistics(this, t.live(), Some(statistics_median), StatisticUnit::Time);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"stddev".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::compute_statistics(this, t.live(), Some(statistics_std_dev), StatisticUnit::Time);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"cv".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::compute_statistics(this, t.live(), Some(statistics_cv), StatisticUnit::Percentage);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const BENCHMARK_VTABLE.0.0.slots as *const rt::Table;
        function_3::<i32, UniquePtrThreadRunnerBase>::destroy(&raw mut (*this).threadrunner);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).teardown);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).setup);
        VectorI32Allocator::destroy(&raw mut (*this).thread_counts);
        VectorStatistics::destroy_2(&raw mut (*this).statistics);
        VectorIsizeVectorAllocator::destroy_2(&raw mut (*this).args);
        VectorStringAllocator::destroy_2(&raw mut (*this).arg_names);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }

    pub unsafe fn name(this: *mut Self, name: *const basic_string<i8>) -> *mut Self {
        Self::set_name(this, name);
        this
    }

    pub unsafe fn arg(this: *mut Self, x: isize) -> *mut Self {
        get_null_log_instance();
        {
            let mut t = rt::room!([isize; 1]);
            rt::temp!(t_2, VectorIsizeAllocator);
            VectorIsizeAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<isize> {
                    __begin: {
                        t = [x];
                        &raw const t
                    } as *const isize,
                    __size: 1,
                },
            );
            VectorIsizeVectorAllocator::push_back_move(&raw mut (*this).args, t_2.live());
        }
        this
    }

    pub unsafe fn unit(this: *mut Self, unit: TimeUnit) -> *mut Self {
        (*this).time_unit = unit;
        (*this).use_default_time_unit = false;
        this
    }

    pub unsafe fn range(this: *mut Self, start: isize, limit: isize) -> *mut Self {
        get_null_log_instance();
        rt::scoped!(VectorIsizeAllocator, arglist = VectorIsizeAllocator::new());
        add_range_isize(&raw mut arglist, start, limit, (*this).range_multiplier);
        for i in rt::values(
            VectorIsizeAllocator::begin(&raw mut arglist).__i,
            VectorIsizeAllocator::end(&raw mut arglist).__i,
        ) {
            {
                let mut t = rt::room!([isize; 1]);
                rt::temp!(t_2, VectorIsizeAllocator);
                VectorIsizeAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<isize> {
                        __begin: {
                            t = [i];
                            &raw const t
                        } as *const isize,
                        __size: 1,
                    },
                );
                VectorIsizeVectorAllocator::push_back_move(&raw mut (*this).args, t_2.live());
            }
        }
        this
    }

    pub unsafe fn ranges(this: *mut Self, ranges: *const VectorIsizePairAllocator) -> *mut Self {
        get_null_log_instance();
        rt::object!(arglists = VectorIsizeVectorAllocator::construct(VectorIsizePairAllocator::size(ranges)));
        let mut i: usize = 0;
        while i < VectorIsizePairAllocator::size(ranges) {
            add_range_isize(
                VectorIsizeVectorAllocator::index(arglists, i),
                (*VectorIsizePairAllocator::index_const(ranges, i)).first,
                (*VectorIsizePairAllocator::index_const(ranges, i)).second,
                (*this).range_multiplier,
            );
            i += 1;
        }
        Self::args_product(this, arglists);
        this
    }

    pub unsafe fn args_product(this: *mut Self, arglists: *const VectorIsizeVectorAllocator) -> *mut Self {
        get_null_log_instance();
        rt::object!(
            indices = VectorElementOfImplCorpusTypeAllocator::construct(VectorIsizeVectorAllocator::size(arglists))
        );
        let total = accumulate_isize(
            begin_2::<VectorIsizeVectorAllocator, __wrap_iter<*const VectorIsizeAllocator>>(arglists),
            end_2::<VectorIsizeVectorAllocator, __wrap_iter<*const VectorIsizeAllocator>>(arglists),
            1,
            ArgsProductClosure { _empty: 0 },
        );
        rt::scoped!(VectorIsizeAllocator, args = VectorIsizeAllocator::new());
        VectorIsizeAllocator::reserve(&raw mut args, VectorIsizeVectorAllocator::size(arglists));
        for _ in 0..total {
            let mut arg: usize = 0;
            while arg < VectorIsizeVectorAllocator::size(arglists) {
                VectorIsizeAllocator::push_back(
                    &raw mut args,
                    *VectorIsizeAllocator::index_const(
                        VectorIsizeVectorAllocator::index_const(arglists, arg),
                        *VectorElementOfImplCorpusTypeAllocator::index(indices, arg),
                    ),
                );
                arg += 1;
            }
            VectorIsizeVectorAllocator::push_back_vector(&raw mut (*this).args, &raw const args);
            VectorIsizeAllocator::clear(&raw mut args);
            let mut arg: usize = 0;
            loop {
                *VectorElementOfImplCorpusTypeAllocator::index(indices, arg) = rt::rem(
                    (*VectorElementOfImplCorpusTypeAllocator::index(indices, arg)).wrapping_add(1),
                    VectorIsizeAllocator::size(VectorIsizeVectorAllocator::index_const(arglists, arg)),
                );
                let v = arg;
                arg = v.wrapping_add(1);
                if !(*VectorElementOfImplCorpusTypeAllocator::index(indices, v) == 0
                    && arg < VectorIsizeVectorAllocator::size(arglists))
                {
                    break;
                }
            }
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgsProductClosure {
    pub _empty: u8,
}

impl ArgsProductClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, res: usize, arglist: *const VectorIsizeAllocator) -> usize {
        res.wrapping_mul(VectorIsizeAllocator::size(arglist))
    }
}

impl Benchmark {
    pub unsafe fn arg_name(this: *mut Self, name: *const basic_string<i8>) -> *mut Self {
        get_null_log_instance();
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            <basic_string<i8>>::construct_copy(t.p() as *mut basic_string<i8>, name);
            VectorStringAllocator::assign_initializer_list_string(
                &raw mut (*this).arg_names,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
            );
        }
        this
    }

    pub unsafe fn arg_names(this: *mut Self, names: *const VectorStringAllocator) -> *mut Self {
        get_null_log_instance();
        VectorStringAllocator::assign_x_string_basic_string(&raw mut (*this).arg_names, names);
        this
    }

    pub unsafe fn dense_range(this: *mut Self, start: isize, limit: isize, step: i32) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        let mut arg = start;
        while arg <= limit {
            {
                let mut t = rt::room!([isize; 1]);
                rt::temp!(t_2, VectorIsizeAllocator);
                VectorIsizeAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<isize> {
                        __begin: {
                            t = [arg];
                            &raw const t
                        } as *const isize,
                        __size: 1,
                    },
                );
                VectorIsizeVectorAllocator::push_back_move(&raw mut (*this).args, t_2.live());
            }
            arg = arg.wrapping_add(step as isize);
        }
        this
    }

    pub unsafe fn args(this: *mut Self, args: *const VectorIsizeAllocator) -> *mut Self {
        get_null_log_instance();
        VectorIsizeVectorAllocator::push_back_vector(&raw mut (*this).args, args);
        this
    }

    pub unsafe fn apply(
        this: *mut Self,
        custom_arguments: *const function<*const __policy_storage, *mut Self>,
    ) -> *mut Self {
        function::<*const __policy_storage, *mut Self>::call_3(custom_arguments, this);
        this
    }

    pub unsafe fn setup(this: *mut Self, setup: *mut function<*const __policy_storage, *const State>) -> *mut Self {
        get_null_log_instance();
        function::<*const __policy_storage, *const State>::assign_move(&raw mut (*this).setup, setup);
        this
    }

    pub unsafe fn setup_fn(
        this: *mut Self,
        setup: *const function<*const __policy_storage, *const State>,
    ) -> *mut Self {
        get_null_log_instance();
        function::<*const __policy_storage, *const State>::assign(&raw mut (*this).setup, setup);
        this
    }

    pub unsafe fn teardown(
        this: *mut Self,
        teardown: *mut function<*const __policy_storage, *const State>,
    ) -> *mut Self {
        get_null_log_instance();
        function::<*const __policy_storage, *const State>::assign_move(&raw mut (*this).teardown, teardown);
        this
    }

    pub unsafe fn teardown_fn(
        this: *mut Self,
        teardown: *const function<*const __policy_storage, *const State>,
    ) -> *mut Self {
        get_null_log_instance();
        function::<*const __policy_storage, *const State>::assign(&raw mut (*this).teardown, teardown);
        this
    }

    pub unsafe fn range_multiplier(this: *mut Self, multiplier: i32) -> *mut Self {
        get_null_log_instance();
        (*this).range_multiplier = multiplier;
        this
    }

    pub unsafe fn min_time(this: *mut Self, t: f64) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        (*this).min_time = t;
        this
    }

    pub unsafe fn min_warm_up_time(this: *mut Self, t: f64) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        (*this).min_warmup_time = t;
        this
    }

    pub unsafe fn iterations(this: *mut Self, n: isize) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        (*this).iterations = n;
        this
    }

    pub unsafe fn repetitions(this: *mut Self, n: i32) -> *mut Self {
        get_null_log_instance();
        (*this).repetitions = n;
        this
    }

    pub unsafe fn report_aggregates_only(this: *mut Self, value: bool) -> *mut Self {
        (*this).aggregation_report_mode =
            if value { AggregationReportMode::ARM_ReportAggregatesOnly } else { AggregationReportMode::ARM_Default };
        this
    }

    pub unsafe fn display_aggregates_only(this: *mut Self, value: bool) -> *mut Self {
        // If we were called, the report mode is no longer 'unspecified', in any case.
        (*this).aggregation_report_mode = AggregationReportMode::aggregation_report_mode(
            (*this).aggregation_report_mode as u32 | AggregationReportMode::ARM_Default as u32,
        );
        if value {
            (*this).aggregation_report_mode = AggregationReportMode::aggregation_report_mode(
                (*this).aggregation_report_mode as u32 | AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32,
            );
        } else {
            (*this).aggregation_report_mode = AggregationReportMode::aggregation_report_mode(
                (*this).aggregation_report_mode as u32
                    & !(AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32),
            );
        }
        this
    }

    pub unsafe fn measure_process_cpu_time(this: *mut Self) -> *mut Self {
        // Can be used together with use_real_time() / use_manual_time().
        (*this).measure_process_cpu_time = true;
        this
    }

    pub unsafe fn use_real_time(this: *mut Self) -> *mut Self {
        shl_i8_array::<57>(
            get_null_log_instance(),
            rt::literal(b"Cannot set UseRealTime and UseManualTime simultaneously.\0"),
        );
        (*this).use_real_time = true;
        this
    }

    pub unsafe fn use_manual_time(this: *mut Self) -> *mut Self {
        shl_i8_array::<57>(
            get_null_log_instance(),
            rt::literal(b"Cannot set UseRealTime and UseManualTime simultaneously.\0"),
        );
        (*this).use_manual_time = true;
        this
    }

    pub unsafe fn complexity(this: *mut Self, complexity: BigO) -> *mut Self {
        (*this).complexity = complexity;
        this
    }

    pub unsafe fn complexity_fn(this: *mut Self, complexity: Option<unsafe fn(isize) -> f64>) -> *mut Self {
        (*this).complexity_lambda = complexity;
        (*this).complexity = BigO::oLambda;
        this
    }

    pub unsafe fn compute_statistics(
        this: *mut Self,
        name: *const basic_string<i8>,
        mut statistics: Option<unsafe fn(*const VectorF64Allocator) -> f64>,
        mut unit: StatisticUnit,
    ) -> *mut Self {
        VectorStatistics::emplace_back_ref_3::<
            basic_string<i8>,
            Option<unsafe fn(*const VectorF64Allocator) -> f64>,
            StatisticUnit,
            Option<unsafe fn(*const VectorF64Allocator) -> f64>,
        >(&raw mut (*this).statistics, name, &raw mut statistics, &raw mut unit);
        this
    }

    pub unsafe fn threads(this: *mut Self, t: i32) -> *mut Self {
        get_null_log_instance();
        VectorI32Allocator::push_back(&raw mut (*this).thread_counts, t);
        this
    }

    pub unsafe fn thread_range(this: *mut Self, min_threads: i32, max_threads: i32, mult: i32) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        add_range_i32(&raw mut (*this).thread_counts, min_threads, max_threads, mult);
        this
    }

    pub unsafe fn dense_thread_range(this: *mut Self, min_threads: i32, max_threads: i32, stride: i32) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        let mut i = min_threads;
        while i < max_threads {
            VectorI32Allocator::push_back(&raw mut (*this).thread_counts, i);
            i = i.wrapping_add(stride);
        }
        VectorI32Allocator::push_back(&raw mut (*this).thread_counts, max_threads);
        this
    }

    pub unsafe fn thread_per_cpu(this: *mut Self) -> *mut Self {
        VectorI32Allocator::push_back(&raw mut (*this).thread_counts, (*CPUInfo::get()).num_cpus);
        this
    }

    pub unsafe fn thread_runner(
        this: *mut Self,
        factory: *mut function_3<i32, UniquePtrThreadRunnerBase>,
    ) -> *mut Self {
        function_3::<i32, UniquePtrThreadRunnerBase>::assign_move(&raw mut (*this).threadrunner, factory);
        this
    }

    pub unsafe fn set_name(this: *mut Self, name: *const basic_string<i8>) {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).name, name);
    }

    pub unsafe fn get_name(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).name) }

    pub unsafe fn args_cnt(this: *const Self) -> i32 {
        if VectorIsizeVectorAllocator::empty(&raw const (*this).args) {
            if VectorStringAllocator::empty(&raw const (*this).arg_names) {
                return -1;
            }
            return VectorStringAllocator::size(&raw const (*this).arg_names) as i32;
        }
        VectorIsizeAllocator::size(VectorIsizeVectorAllocator::front_const(&raw const (*this).args)) as i32
    }

    pub unsafe fn get_arg_name(this: *const Self, arg: i32) -> *const i8 {
        get_null_log_instance();
        let uarg = arg as usize;
        get_null_log_instance();
        <basic_string<i8>>::c_str(VectorStringAllocator::index_const(&raw const (*this).arg_names, uarg))
    }

    pub unsafe fn get_time_unit(this: *const Self) -> TimeUnit {
        if (*this).use_default_time_unit { get_default_time_unit() } else { (*this).time_unit }
    }
}

impl FunctionBenchmark {
    // =============================================================================//
    //                            FunctionBenchmark
    // =============================================================================//

    pub unsafe fn run(this: *mut Self, st: *mut State) { rt::known((*this).func)(st); }
}

pub unsafe fn clear_registered_benchmarks() { BenchmarkFamilies::clear_benchmarks(BenchmarkFamilies::get_instance()); }

pub unsafe fn create_range(ret: *mut VectorIsizeAllocator, lo: isize, hi: isize, multi: i32) {
    *ret = VectorIsizeAllocator::new();
    let _args = rt::guard(ret);
    add_range_isize(ret, lo, hi, multi);
    core::mem::forget(_args);
}

pub unsafe fn create_dense_range(ret: *mut VectorIsizeAllocator, start: isize, limit: isize, step: i32) {
    get_null_log_instance();
    *ret = VectorIsizeAllocator::new();
    let _args = rt::guard(ret);
    let mut arg = start;
    while arg <= limit {
        VectorIsizeAllocator::push_back(ret, arg);
        arg = arg.wrapping_add(step as isize);
    }
    core::mem::forget(_args);
}
