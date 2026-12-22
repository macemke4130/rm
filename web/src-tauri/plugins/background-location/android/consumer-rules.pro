# R8 rules for release builds. R8 shrinks the app by deleting code it thinks is never used.
# These rules are added to the app's own rules automatically (consumerProguardFiles).

# Android's WorkManager creates BackgroundWorker by its class name at run time and then
# calls doWork(). R8 can't see that, so without this rule it deletes doWork() and the
# background job silently does nothing (location reports and activity alerts stop).
# Debug builds aren't shrunk, so this only shows up in release APKs.
-keep class com.lucasmace.backgroundlocation.BackgroundWorker { *; }
