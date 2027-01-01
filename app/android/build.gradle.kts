// AvaFlow: force plugin subprojects to compileSdk 36 — file_picker's
// flutter_plugin_android_lifecycle requires AAR metadata compiled against
// SDK 36. afterEvaluate is required because each plugin's own build script
// sets compileSdk AFTER the plugin applies; registering here (before
// evaluationDependsOn below evaluates :app and cascades) fires for every
// subproject that isn't evaluated yet.
subprojects {
    afterEvaluate {
        if (plugins.hasPlugin("com.android.library")) {
            extensions.configure<com.android.build.gradle.LibraryExtension>("android") {
                compileSdk = 36
            }
        }
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}

val newBuildDir: Directory =
    rootProject.layout.buildDirectory
        .dir("../../build")
        .get()
rootProject.layout.buildDirectory.value(newBuildDir)

subprojects {
    val newSubprojectBuildDir: Directory = newBuildDir.dir(project.name)
    project.layout.buildDirectory.value(newSubprojectBuildDir)
}
subprojects {
    project.evaluationDependsOn(":app")
}


tasks.register<Delete>("clean") {
    delete(rootProject.layout.buildDirectory)
}
