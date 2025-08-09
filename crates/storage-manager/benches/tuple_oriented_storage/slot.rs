use criterion::{black_box, criterion_group, criterion_main, Criterion};
use storage_manager::tuple_oriented_storage::slot::{Slot, SlotFlags};


fn bench_slot_new(c: &mut Criterion) {
    c.bench_function("slot new", |b| {
        b.iter(|| Slot::new(black_box(1000), black_box(1000), black_box(SlotFlags::InUse)))
    });
}

fn bench_slot_creation(c: &mut Criterion) {
    c.bench_function("slot creation x1000", |b| {
        b.iter(|| {
            let mut s = 0;
            for i in 0..1000 {
                let slot = Slot::new(i % 10, i as u16 % 8192, SlotFlags::InUse);
                s += slot.offset() as u32;
            }
            black_box(s)
        });
    });
}

fn bench_slot_offset(c: &mut Criterion) {
    let slot = Slot::new(1000, 1000, SlotFlags::InUse);
    c.bench_function("slot offset", |b| {
        b.iter(|| slot.offset())
    });
}



criterion_group!(benches, bench_slot_new, bench_slot_offset, bench_slot_creation);
criterion_main!(benches);