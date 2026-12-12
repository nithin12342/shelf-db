; ModuleID = '/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/sheaf-db/csrc/src/simd_pullback.cpp'
source_filename = "/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/sheaf-db/csrc/src/simd_pullback.cpp"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-linux-gnu"

%struct.PullbackBatch = type { i64, ptr, ptr, ptr, ptr, i32, i32, i32, i32, [2 x i32] }

@.str = private unnamed_addr constant [7 x i8] c"scalar\00", align 1

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none) uwtable
define dso_local i32 @sheaf_pullback_backend_id() local_unnamed_addr #0 {
  ret i32 0
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(none) uwtable
define dso_local nonnull ptr @sheaf_pullback_backend_name() local_unnamed_addr #0 {
  ret ptr @.str
}

; Function Attrs: mustprogress nofree norecurse nosync nounwind memory(argmem: readwrite) uwtable
define dso_local i32 @sheaf_pullback_intersect(ptr noundef readonly %0, ptr noundef readonly %1, i64 noundef %2, ptr noundef writeonly %3) local_unnamed_addr #1 {
  %5 = icmp eq ptr %0, null
  %6 = icmp eq ptr %1, null
  %7 = or i1 %5, %6
  %8 = icmp eq ptr %3, null
  %9 = or i1 %7, %8
  br i1 %9, label %22, label %10

10:                                               ; preds = %4
  %11 = icmp eq i64 %2, 0
  br i1 %11, label %22, label %12

12:                                               ; preds = %10, %12
  %13 = phi i64 [ %20, %12 ], [ 0, %10 ]
  %14 = getelementptr inbounds i64, ptr %0, i64 %13
  %15 = load i64, ptr %14, align 8
  %16 = getelementptr inbounds i64, ptr %1, i64 %13
  %17 = load i64, ptr %16, align 8
  %18 = and i64 %17, %15
  %19 = getelementptr inbounds i64, ptr %3, i64 %13
  store i64 %18, ptr %19, align 8
  %20 = add nuw i64 %13, 1
  %21 = icmp eq i64 %20, %2
  br i1 %21, label %22, label %12, !llvm.loop !5

22:                                               ; preds = %12, %10, %4
  %23 = phi i32 [ -1, %4 ], [ 0, %10 ], [ 0, %12 ]
  ret i32 %23
}

; Function Attrs: mustprogress nofree nosync nounwind memory(argmem: readwrite) uwtable
define dso_local i64 @sheaf_pullback_extract(ptr noundef readonly %0, i64 noundef %1, ptr noundef writeonly %2, i64 noundef %3) local_unnamed_addr #2 {
  %5 = icmp ne ptr %0, null
  %6 = icmp ne ptr %2, null
  %7 = and i1 %5, %6
  %8 = icmp ne i64 %1, 0
  %9 = and i1 %7, %8
  br i1 %9, label %13, label %44

10:                                               ; preds = %41
  %11 = add nuw i64 %15, 1
  %12 = icmp eq i64 %11, %1
  br i1 %12, label %44, label %13, !llvm.loop !8

13:                                               ; preds = %4, %10
  %14 = phi i64 [ %43, %10 ], [ undef, %4 ]
  %15 = phi i64 [ %11, %10 ], [ 0, %4 ]
  %16 = phi i64 [ %42, %10 ], [ 0, %4 ]
  %17 = getelementptr inbounds i64, ptr %0, i64 %15
  %18 = load i64, ptr %17, align 8
  %19 = shl i64 %15, 6
  br label %20

20:                                               ; preds = %37, %13
  %21 = phi i64 [ %16, %13 ], [ %38, %37 ]
  %22 = phi i64 [ %18, %13 ], [ %39, %37 ]
  %23 = phi i64 [ %14, %13 ], [ %40, %37 ]
  %24 = icmp eq i64 %22, 0
  br i1 %24, label %41, label %25

25:                                               ; preds = %20
  %26 = icmp ult i64 %21, %3
  br i1 %26, label %27, label %41

27:                                               ; preds = %25
  %28 = tail call i64 @llvm.cttz.i64(i64 %22, i1 true), !range !9
  %29 = or i64 %28, %19
  %30 = icmp ult i64 %29, 4294967296
  br i1 %30, label %31, label %37

31:                                               ; preds = %27
  %32 = trunc i64 %29 to i32
  %33 = getelementptr inbounds i32, ptr %2, i64 %21
  store i32 %32, ptr %33, align 4
  %34 = add nuw i64 %21, 1
  %35 = add i64 %22, -1
  %36 = and i64 %35, %22
  br label %37

37:                                               ; preds = %31, %27
  %38 = phi i64 [ %34, %31 ], [ %21, %27 ]
  %39 = phi i64 [ %36, %31 ], [ %22, %27 ]
  %40 = phi i64 [ %23, %31 ], [ %21, %27 ]
  br i1 %30, label %20, label %41, !llvm.loop !10

41:                                               ; preds = %20, %25, %37
  %42 = phi i64 [ %38, %37 ], [ %21, %25 ], [ %21, %20 ]
  %43 = phi i64 [ %40, %37 ], [ %21, %25 ], [ %23, %20 ]
  br i1 %24, label %10, label %44

44:                                               ; preds = %10, %41, %4
  %45 = phi i64 [ 0, %4 ], [ %43, %41 ], [ %42, %10 ]
  ret i64 %45
}

; Function Attrs: mustprogress nofree nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable
define dso_local i32 @sheaf_pullback_batch(ptr noundef %0) local_unnamed_addr #3 {
  %2 = icmp eq ptr %0, null
  br i1 %2, label %68, label %3

3:                                                ; preds = %1
  %4 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 1
  %5 = load ptr, ptr %4, align 8
  %6 = icmp eq ptr %5, null
  br i1 %6, label %68, label %7

7:                                                ; preds = %3
  %8 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 2
  %9 = load ptr, ptr %8, align 8
  %10 = icmp eq ptr %9, null
  br i1 %10, label %68, label %11

11:                                               ; preds = %7
  %12 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 3
  %13 = load ptr, ptr %12, align 8
  %14 = icmp eq ptr %13, null
  br i1 %14, label %68, label %15

15:                                               ; preds = %11
  %16 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 4
  %17 = load ptr, ptr %16, align 8
  %18 = icmp eq ptr %17, null
  br i1 %18, label %68, label %19

19:                                               ; preds = %15
  %20 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 5
  %21 = load i32, ptr %20, align 8
  %22 = icmp eq i32 %21, 0
  br i1 %22, label %68, label %23

23:                                               ; preds = %19
  %24 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 6
  %25 = load i32, ptr %24, align 4
  %26 = icmp eq i32 %25, 0
  br i1 %26, label %68, label %27

27:                                               ; preds = %23
  %28 = zext i32 %21 to i64
  br label %29

29:                                               ; preds = %27, %29
  %30 = phi i64 [ %37, %29 ], [ 0, %27 ]
  %31 = getelementptr inbounds i64, ptr %5, i64 %30
  %32 = load i64, ptr %31, align 8
  %33 = getelementptr inbounds i64, ptr %9, i64 %30
  %34 = load i64, ptr %33, align 8
  %35 = and i64 %34, %32
  %36 = getelementptr inbounds i64, ptr %13, i64 %30
  store i64 %35, ptr %36, align 8
  %37 = add nuw nsw i64 %30, 1
  %38 = icmp eq i64 %37, %28
  br i1 %38, label %39, label %29, !llvm.loop !5

39:                                               ; preds = %29
  %40 = load i32, ptr %20, align 8
  %41 = zext i32 %40 to i64
  %42 = icmp eq i32 %40, 0
  br i1 %42, label %45, label %43

43:                                               ; preds = %39
  %44 = load ptr, ptr %12, align 8
  br label %51

45:                                               ; preds = %51, %39
  %46 = phi i64 [ -1, %39 ], [ %57, %51 ]
  %47 = phi i64 [ 0, %39 ], [ %59, %51 ]
  %48 = load i32, ptr %24, align 4
  %49 = zext i32 %48 to i64
  %50 = icmp ugt i64 %47, %49
  br i1 %50, label %68, label %62

51:                                               ; preds = %43, %51
  %52 = phi i64 [ 0, %43 ], [ %60, %51 ]
  %53 = phi i64 [ 0, %43 ], [ %59, %51 ]
  %54 = phi i64 [ -1, %43 ], [ %57, %51 ]
  %55 = getelementptr inbounds i64, ptr %44, i64 %52
  %56 = load i64, ptr %55, align 8
  %57 = and i64 %56, %54
  %58 = tail call i64 @llvm.ctpop.i64(i64 %56), !range !9
  %59 = add i64 %58, %53
  %60 = add nuw nsw i64 %52, 1
  %61 = icmp eq i64 %60, %41
  br i1 %61, label %45, label %51, !llvm.loop !11

62:                                               ; preds = %45
  store i64 %46, ptr %0, align 8
  %63 = load ptr, ptr %12, align 8
  %64 = load ptr, ptr %16, align 8
  %65 = tail call i64 @sheaf_pullback_extract(ptr noundef %63, i64 noundef %41, ptr noundef %64, i64 noundef %49)
  %66 = trunc i64 %65 to i32
  %67 = getelementptr inbounds %struct.PullbackBatch, ptr %0, i64 0, i32 7
  store i32 %66, ptr %67, align 8
  br label %68

68:                                               ; preds = %45, %62, %19, %23, %3, %7, %11, %15, %1
  %69 = phi i32 [ -1, %1 ], [ -1, %15 ], [ -1, %11 ], [ -1, %7 ], [ -1, %3 ], [ -1, %23 ], [ -1, %19 ], [ 0, %62 ], [ -5, %45 ]
  ret i32 %69
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.ctpop.i64(i64) #4

; Function Attrs: mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.cttz.i64(i64, i1 immarg) #4

attributes #0 = { mustprogress nofree norecurse nosync nounwind willreturn memory(none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { mustprogress nofree norecurse nosync nounwind memory(argmem: readwrite) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #2 = { mustprogress nofree nosync nounwind memory(argmem: readwrite) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #3 = { mustprogress nofree nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #4 = { mustprogress nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.linker.options = !{}
!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"Ubuntu clang version 17.0.6 (++20231209124227+6009708b4367-1~exp1~20231209124336.77)"}
!5 = distinct !{!5, !6, !7}
!6 = !{!"llvm.loop.mustprogress"}
!7 = !{!"llvm.loop.unroll.disable"}
!8 = distinct !{!8, !6, !7}
!9 = !{i64 0, i64 65}
!10 = distinct !{!10, !6, !7}
!11 = distinct !{!11, !6, !7}
