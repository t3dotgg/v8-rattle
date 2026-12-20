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
use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_2, end_2};
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::string::{eq_str, string};
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::{VectorBenchmark, VectorIsizePair, VectorIsizeVector, vector};
use crate::test_::benchmarks::cpp::copies::lib::numeric::accumulate_isize;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    BENCHMARK_VTABLE, Benchmark, BenchmarkVtable, FunctionBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkName;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, StatisticUnit, Statistics,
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
pub unsafe fn add_powers_i32(
    dst: *mut vector<i32, allocator<i32>>,
    lo: i32,
    hi: i32,
    mult: i32,
) -> __wrap_iter<*mut i32> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = vector::<i32, allocator<i32>>::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: i32 = 1;
    while i <= hi {
        if i >= lo {
            vector::<i32, allocator<i32>>::push_back_copy(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_I32, mult) {
            break;
        }
        i = i.wrapping_mul(mult);
    }
    vector::<i32, allocator<i32>>::begin_mut(dst).add(start_offset as i32 as isize)
}

pub unsafe fn add_powers_isize(
    dst: *mut vector<isize, allocator<isize>>,
    lo: isize,
    hi: isize,
    mult: i32,
) -> __wrap_iter<*mut isize> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = vector::<isize, allocator<isize>>::size(dst);
    // Space out the values in multiples of "mult"
    let mut i: isize = 1;
    while i <= hi {
        if i >= lo {
            vector::<isize, allocator<isize>>::push_back_copy(dst, i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_ISIZE, mult as isize) {
            break;
        }
        i = i.wrapping_mul(mult as isize);
    }
    vector::<isize, allocator<isize>>::begin_mut(dst).add(start_offset as i32 as isize)
}

pub const ADD_POWERS_KMAX_I32: i32 = i32::MAX;

pub const ADD_POWERS_KMAX_ISIZE: isize = isize::MAX;

pub unsafe fn add_negated_powers_i32(dst: *mut vector<i32, allocator<i32>>, lo: i32, hi: i32, mult: i32) {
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
        vector::<i32, allocator<i32>>::end_mut(dst),
        AddNegatedPowersClosure::<i32> { _empty: 0, _of: std::marker::PhantomData },
    );
    reverse::<__wrap_iter<*mut i32>, 0>(it, vector::<i32, allocator<i32>>::end_mut(dst));
}

pub unsafe fn add_negated_powers_isize(dst: *mut vector<isize, allocator<isize>>, lo: isize, hi: isize, mult: i32) {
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
        vector::<isize, allocator<isize>>::end_mut(dst),
        AddNegatedPowersClosure::<isize> { _empty: 0, _of: std::marker::PhantomData },
    );
    reverse::<__wrap_iter<*mut isize>, 0>(it, vector::<isize, allocator<isize>>::end_mut(dst));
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

rt::forward!(AddNegatedPowersClosure<i32> as CallWithArgs<*mut i32, ()>: call(this: *const Self, t: *mut i32) = AddNegatedPowersClosure::<i32>::call);
rt::forward!(AddNegatedPowersClosure<isize> as CallWithArgs<*mut isize, ()>: call(this: *const Self, t: *mut isize) = AddNegatedPowersClosure::<isize>::call);

pub unsafe fn add_range_i32(dst: *mut vector<i32, allocator<i32>>, lo: i32, hi: i32, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    vector::<i32, allocator<i32>>::push_back_copy(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        vector::<i32, allocator<i32>>::push_back_copy(dst, hi);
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
        vector::<i32, allocator<i32>>::push_back_move(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_i32(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *vector::<i32, allocator<i32>>::back_mut(dst) {
        vector::<i32, allocator<i32>>::push_back_copy(dst, hi);
    }
}

pub unsafe fn add_range_isize(dst: *mut vector<isize, allocator<isize>>, lo: isize, hi: isize, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    vector::<isize, allocator<isize>>::push_back_copy(dst, lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        vector::<isize, allocator<isize>>::push_back_copy(dst, hi);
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
        vector::<isize, allocator<isize>>::push_back_move(dst, 0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_isize(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *vector::<isize, allocator<isize>>::back_mut(dst) {
        vector::<isize, allocator<isize>>::push_back_copy(dst, hi);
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
    pub unsafe fn add_benchmark(
        this: *mut Self,
        mut family: unique_ptr<Benchmark, default_delete<Benchmark>>,
    ) -> usize {
        let _family = rt::guard(&raw mut family);
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex));
        let index = VectorBenchmark::size(&raw const (*this).families);
        VectorBenchmark::push_back(&raw mut (*this).families, &raw mut family);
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
        spec_: *mut string,
        benchmarks: *mut vector<BenchmarkInstance, allocator<BenchmarkInstance>>,
        err_stream: *mut ostream,
    ) -> bool {
        get_null_log_instance();
        let err = err_stream;
        // Make regular expression out of command-line flag
        rt::scoped!(string, error_msg = string::new());
        rt::object!(re = Regex::construct());
        let mut is_negative_filter = false;
        if *string::index_mut(spec_, 0) as u8 == b'-' {
            string::replace_s(spec_, 0, 1, rt::EMPTY.as_ptr());
            is_negative_filter = true;
        }
        if !Regex::init(re, spec_, &raw mut error_msg) {
            print_i8(
                print_string(print_str(err, c"Could not compile benchmark re: ".as_ptr()), &raw const error_msg),
                b'\n' as i8,
            );
            return false;
        }
        // Special list of thread counts to use when none are specified
        rt::scoped!(vector<i32, allocator<i32>>, one_thread = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::<i32>::of(&[1])));
        let mut next_family_index: i32 = 0;
        let _l = rt::scoped(MutexLock::new(&raw mut (*this).mutex));
        for family in rt::each(
            VectorBenchmark::begin_mut(&raw mut (*this).families).__i,
            VectorBenchmark::end_mut(&raw mut (*this).families).__i,
        ) {
            let family_index = next_family_index;
            let mut per_family_instance_index: i32 = 0;
            // Family was deleted or benchmark doesn't match
            if !(*family).to_bool() {
                continue;
            }
            if Benchmark::args_cnt((*family).arrow()) == -1 {
                Benchmark::args((*family).arrow(), &rt::scoped(vector::<isize, allocator<isize>>::new()).0);
            }
            let thread_counts: *const vector<i32, allocator<i32>> =
                if vector::<i32, allocator<i32>>::empty(&raw const (*(*family).arrow()).thread_counts) {
                    &raw const one_thread
                } else {
                    &raw const (*(*family).arrow()).thread_counts
                };
            let family_size =
                VectorIsizeVector::size(&raw const (*(*family).arrow()).args)
                    .wrapping_mul(vector::<i32, allocator<i32>>::size(thread_counts));
            // The benchmark will be run at least 'family_size' different inputs.
            // If 'family_size' is very large warn the user.
            if family_size > MAX_FAMILY_SIZE {
                print_str(
                    ostream::shl_usize(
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
                vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::reserve_3(
                    benchmarks,
                    vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::size(benchmarks)
                        .wrapping_add(family_size),
                );
            }
            let range = &raw mut (*(*family).arrow()).args;
            for args in rt::each(VectorIsizeVector::begin_mut(range).__i, VectorIsizeVector::end_mut(range).__i) {
                for num_threads in rt::values(
                    vector::<i32, allocator<i32>>::begin(thread_counts).__i,
                    vector::<i32, allocator<i32>>::end(thread_counts).__i,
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
                    rt::object!(string, full_name = BenchmarkName::str(BenchmarkInstance::name(instance)));
                    if string::rfind_str(full_name, DISABLED_PREFIX.p() as *const i8, 0) != 0
                        && ((Regex::match_(re, full_name) && !is_negative_filter)
                            || (!Regex::match_(re, full_name) && is_negative_filter))
                    {
                        vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::push_back_move_2(
                            benchmarks, instance,
                        );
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

pub unsafe fn register_benchmark_internal(
    mut bench: unique_ptr<Benchmark, default_delete<Benchmark>>,
) -> *mut Benchmark {
    let _bench = rt::guard(&raw mut bench);
    let bench_ptr = bench.get();
    let families = BenchmarkFamilies::get_instance();
    BenchmarkFamilies::add_benchmark(
        families,
        unique_ptr::<Benchmark, default_delete<Benchmark>>::new_move(&raw mut bench),
    );
    bench_ptr
}

/// FIXME: This function is a hack so that benchmark.cc can access
/// `BenchmarkFamilies`
pub unsafe fn find_benchmarks_internal(
    re: *const string,
    benchmarks: *mut vector<BenchmarkInstance, allocator<BenchmarkInstance>>,
    err: *mut ostream,
) -> bool {
    BenchmarkFamilies::find_benchmarks(
        BenchmarkFamilies::get_instance(),
        &mut rt::scoped(string::new_copy(re)).0,
        benchmarks,
        err,
    )
}

impl Benchmark {
    // =============================================================================//
    //                               Benchmark
    // =============================================================================//

    pub unsafe fn construct(this: *mut Self, name: *const string) {
        (*this).vptr = rt::table!(BENCHMARK_VTABLE);
        (*this).name = string::new_copy(name);
        (*this).aggregation_report_mode = AggregationReportMode::ARM_Unspecified;
        (*this).arg_names = vector::<string, allocator<string>>::new();
        (*this).args = VectorIsizeVector::new();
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
        (*this).complexity = BigO::ONone;
        (*this).complexity_lambda = None;
        (*this).statistics = vector::<Statistics, allocator<Statistics>>::new();
        (*this).thread_counts = vector::<i32, allocator<i32>>::new();
        (*this).setup = function::<*const __policy_storage, *const State>::new();
        (*this).teardown = function::<*const __policy_storage, *const State>::new();
        (*this).threadrunner = function_14::new();
        Self::compute_statistics(
            this,
            &rt::scoped(string::with_s(c"mean".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(statistics_mean),
            StatisticUnit::Time,
        );
        Self::compute_statistics(
            this,
            &rt::scoped(string::with_s(c"median".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(statistics_median),
            StatisticUnit::Time,
        );
        Self::compute_statistics(
            this,
            &rt::scoped(string::with_s(c"stddev".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(statistics_std_dev),
            StatisticUnit::Time,
        );
        Self::compute_statistics(
            this,
            &rt::scoped(string::with_s(c"cv".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(statistics_cv),
            StatisticUnit::Percentage,
        );
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BenchmarkVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(BENCHMARK_VTABLE);
        function_14::destroy(&raw mut (*this).threadrunner);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).teardown);
        function::<*const __policy_storage, *const State>::destroy(&raw mut (*this).setup);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).thread_counts);
        vector::<Statistics, allocator<Statistics>>::destroy_2(&raw mut (*this).statistics);
        VectorIsizeVector::destroy_2(&raw mut (*this).args);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).arg_names);
        string::destroy(&raw mut (*this).name);
    }
}

rt::forward!(Benchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Benchmark {
    pub unsafe fn name(this: *mut Self, name: *const string) -> *mut Self {
        Self::set_name(this, name);
        this
    }

    pub unsafe fn arg(this: *mut Self, x: isize) -> *mut Self {
        get_null_log_instance();
        VectorIsizeVector::push_back(
            &raw mut (*this).args,
            &mut rt::scoped(vector::<isize, allocator<isize>>::from_initializer_list(initializer_list::of(&[x]))).0,
        );
        this
    }

    pub unsafe fn unit(this: *mut Self, unit: TimeUnit) -> *mut Self {
        (*this).time_unit = unit;
        (*this).use_default_time_unit = false;
        this
    }

    pub unsafe fn range(this: *mut Self, start: isize, limit: isize) -> *mut Self {
        get_null_log_instance();
        rt::scoped!(vector<isize, allocator<isize>>, arglist = vector::<isize, allocator<isize>>::new());
        add_range_isize(&raw mut arglist, start, limit, (*this).range_multiplier);
        for i in rt::values(
            vector::<isize, allocator<isize>>::begin_mut(&raw mut arglist).__i,
            vector::<isize, allocator<isize>>::end_mut(&raw mut arglist).__i,
        ) {
            VectorIsizeVector::push_back(
                &raw mut (*this).args,
                &mut rt::scoped(vector::<isize, allocator<isize>>::from_initializer_list(initializer_list::of(&[i]))).0,
            );
        }
        this
    }

    pub unsafe fn ranges(this: *mut Self, ranges: *const VectorIsizePair) -> *mut Self {
        get_null_log_instance();
        rt::scoped!(VectorIsizeVector, arglists = VectorIsizeVector::with_n(VectorIsizePair::size(ranges)));
        let mut i: usize = 0;
        while i < VectorIsizePair::size(ranges) {
            add_range_isize(
                VectorIsizeVector::index_mut(&raw mut arglists, i),
                (*VectorIsizePair::index(ranges, i)).first,
                (*VectorIsizePair::index(ranges, i)).second,
                (*this).range_multiplier,
            );
            i += 1;
        }
        Self::args_product(this, &raw const arglists);
        this
    }

    pub unsafe fn args_product(this: *mut Self, arglists: *const VectorIsizeVector) -> *mut Self {
        get_null_log_instance();
        rt::scoped!(vector<usize, allocator<usize>>, indices = vector::<usize, allocator<usize>>::with_n(VectorIsizeVector::size(arglists)));
        let total = accumulate_isize(
            begin_2::<VectorIsizeVector, __wrap_iter<*const vector<isize, allocator<isize>>>>(arglists),
            end_2::<VectorIsizeVector, __wrap_iter<*const vector<isize, allocator<isize>>>>(arglists),
            1,
            |res: usize, arglist: *const vector<isize, allocator<isize>>| {
                res.wrapping_mul(vector::<isize, allocator<isize>>::size(arglist))
            },
        );
        rt::scoped!(vector<isize, allocator<isize>>, args = vector::<isize, allocator<isize>>::new());
        vector::<isize, allocator<isize>>::reserve(&raw mut args, VectorIsizeVector::size(arglists));
        for _ in 0..total {
            let mut arg: usize = 0;
            while arg < VectorIsizeVector::size(arglists) {
                vector::<isize, allocator<isize>>::push_back_copy(
                    &raw mut args,
                    *vector::<isize, allocator<isize>>::index(
                        VectorIsizeVector::index(arglists, arg),
                        *vector::<usize, allocator<usize>>::index_mut(&raw mut indices, arg),
                    ),
                );
                arg += 1;
            }
            VectorIsizeVector::push_back_copy_vector(&raw mut (*this).args, &raw const args);
            vector::<isize, allocator<isize>>::clear(&raw mut args);
            let mut arg: usize = 0;
            loop {
                *vector::<usize, allocator<usize>>::index_mut(&raw mut indices, arg) = rt::rem(
                    (*vector::<usize, allocator<usize>>::index_mut(&raw mut indices, arg)).wrapping_add(1),
                    vector::<isize, allocator<isize>>::size(VectorIsizeVector::index(arglists, arg)),
                );
                let v = arg;
                arg = v.wrapping_add(1);
                if !(*vector::<usize, allocator<usize>>::index_mut(&raw mut indices, v) == 0
                    && arg < VectorIsizeVector::size(arglists))
                {
                    break;
                }
            }
        }
        this
    }

    pub unsafe fn arg_name(this: *mut Self, name: *const string) -> *mut Self {
        get_null_log_instance();
        vector::<string, allocator<string>>::assign_initializer_list_initializer_list_2(
            &raw mut (*this).arg_names,
            initializer_list::<string>::of(&rt::scoped([string::new_copy(name)]).0),
        );
        this
    }

    pub unsafe fn arg_names(this: *mut Self, names: *const vector<string, allocator<string>>) -> *mut Self {
        get_null_log_instance();
        vector::<string, allocator<string>>::assign_x_vector_2(&raw mut (*this).arg_names, names);
        this
    }

    pub unsafe fn dense_range(this: *mut Self, start: isize, limit: isize, step: i32) -> *mut Self {
        get_null_log_instance();
        get_null_log_instance();
        let mut arg = start;
        while arg <= limit {
            VectorIsizeVector::push_back(
                &raw mut (*this).args,
                &mut rt::scoped(vector::<isize, allocator<isize>>::from_initializer_list(initializer_list::of(&[arg])))
                    .0,
            );
            arg = arg.wrapping_add(step as isize);
        }
        this
    }

    pub unsafe fn args(this: *mut Self, args: *const vector<isize, allocator<isize>>) -> *mut Self {
        get_null_log_instance();
        VectorIsizeVector::push_back_copy_vector(&raw mut (*this).args, args);
        this
    }

    pub unsafe fn apply(
        this: *mut Self,
        custom_arguments: *const function<*const __policy_storage, *mut Self>,
    ) -> *mut Self {
        function::<*const __policy_storage, *mut Self>::call_2(custom_arguments, this);
        this
    }

    pub unsafe fn setup(this: *mut Self, setup: *mut function<*const __policy_storage, *const State>) -> *mut Self {
        get_null_log_instance();
        function::<*const __policy_storage, *const State>::assign_move(&raw mut (*this).setup, setup);
        this
    }

    pub unsafe fn setup_copy(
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

    pub unsafe fn teardown_copy(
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
        (*this).aggregation_report_mode = AggregationReportMode::from_raw(
            (*this).aggregation_report_mode as u32 | AggregationReportMode::ARM_Default as u32,
        );
        if value {
            (*this).aggregation_report_mode = AggregationReportMode::from_raw(
                (*this).aggregation_report_mode as u32 | AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32,
            );
        } else {
            (*this).aggregation_report_mode = AggregationReportMode::from_raw(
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
        (*this).complexity = BigO::OLambda;
        this
    }

    pub unsafe fn compute_statistics(
        this: *mut Self,
        name: *const string,
        mut statistics: Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
        mut unit: StatisticUnit,
    ) -> *mut Self {
        vector::<Statistics, allocator<Statistics>>::emplace_back_string(
            &raw mut (*this).statistics,
            name,
            &raw mut statistics,
            &raw mut unit,
        );
        this
    }

    pub unsafe fn threads(this: *mut Self, t: i32) -> *mut Self {
        get_null_log_instance();
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).thread_counts, t);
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
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).thread_counts, i);
            i = i.wrapping_add(stride);
        }
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).thread_counts, max_threads);
        this
    }

    pub unsafe fn thread_per_cpu(this: *mut Self) -> *mut Self {
        vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).thread_counts, (*CPUInfo::get()).num_cpus);
        this
    }

    pub unsafe fn thread_runner(this: *mut Self, factory: *mut function_14) -> *mut Self {
        function_14::assign_move(&raw mut (*this).threadrunner, factory);
        this
    }

    pub unsafe fn set_name(this: *mut Self, name: *const string) {
        string::assign_str_str_2(&raw mut (*this).name, name);
    }

    pub unsafe fn get_name(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).name) }

    pub unsafe fn args_cnt(this: *const Self) -> i32 {
        if VectorIsizeVector::empty(&raw const (*this).args) {
            if vector::<string, allocator<string>>::empty(&raw const (*this).arg_names) {
                return -1;
            }
            return vector::<string, allocator<string>>::size(&raw const (*this).arg_names) as i32;
        }
        vector::<isize, allocator<isize>>::size(VectorIsizeVector::front(&raw const (*this).args)) as i32
    }

    pub unsafe fn get_arg_name(this: *const Self, arg: i32) -> *const i8 {
        get_null_log_instance();
        let uarg = arg as usize;
        get_null_log_instance();
        string::c_str(vector::<string, allocator<string>>::index(&raw const (*this).arg_names, uarg))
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

pub unsafe fn create_range(ret: *mut vector<isize, allocator<isize>>, lo: isize, hi: isize, multi: i32) {
    *ret = vector::<isize, allocator<isize>>::new();
    let _args = rt::guard(ret);
    add_range_isize(ret, lo, hi, multi);
    core::mem::forget(_args);
}

pub unsafe fn create_dense_range(ret: *mut vector<isize, allocator<isize>>, start: isize, limit: isize, step: i32) {
    get_null_log_instance();
    *ret = vector::<isize, allocator<isize>>::new();
    let _args = rt::guard(ret);
    let mut arg = start;
    while arg <= limit {
        vector::<isize, allocator<isize>>::push_back_copy(ret, arg);
        arg = arg.wrapping_add(step as isize);
    }
    core::mem::forget(_args);
}
