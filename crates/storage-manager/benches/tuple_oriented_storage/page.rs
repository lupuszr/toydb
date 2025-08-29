use criterion::{Criterion, black_box, criterion_group, criterion_main};
use storage_manager::tuple_oriented_storage::{
    page::{PAGE_SIZE, Page, PageId},
    slot::{Slot, SlotFlags},
    tuple::TupleBytes,
};

fn bench_page_new(c: &mut Criterion) {
    c.bench_function("slot new", |b| {
        b.iter(|| Page::<PAGE_SIZE>::new_data_page(black_box(0), black_box(PageId(0))))
    });
}

fn bench_page_creation(c: &mut Criterion) {
    c.bench_function("page creation x1000", |b| {
        b.iter(|| {
            let mut s = 0;
            for i in 0..1000 {
                let page = Page::<PAGE_SIZE>::new_data_page(black_box(0), black_box(PageId(0)));
            }
            black_box(s)
        });
    });
}

fn bench_page_append_tuple(c: &mut Criterion) {
    c.bench_function("page append_tuple", |b| {
        b.iter_batched(
            || {
                // Setup: Create fresh page for each iteration
                let page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
                let test_data = b"hello world benchmark data";
                let tuple = TupleBytes::from_slice(test_data);
                (page, tuple)
            },
            |(mut page, tuple)| {
                // Benchmark: The actual operation
                black_box(page.append_tuple(&tuple).unwrap())
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_page_append_many_tuples(c: &mut Criterion) {
    c.bench_function("page append 100 tuples", |b| {
        b.iter(|| {
            let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
            let test_data = b"test";
            let tuple = TupleBytes::from_slice(test_data);

            let mut results = 0u32;
            for _ in 0..100 {
                if let Ok(slot_idx) = page.append_tuple(&tuple) {
                    results += slot_idx as u32;
                } else {
                    break; // Page full
                }
            }
            black_box(results)
        });
    });
}

criterion_group!(
    benches,
    bench_page_new,
    bench_page_creation,
    bench_page_append_tuple,
    bench_page_append_many_tuples
);
criterion_main!(benches);
