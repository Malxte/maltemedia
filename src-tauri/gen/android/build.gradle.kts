buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        // Hier wird das Android-Plugin definiert
        classpath("com.android.tools.build:gradle:8.2.1") 
        // Hier wird das Kotlin-Plugin definiert
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:1.9.25")
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}

tasks.register("clean").configure {
    delete(layout.buildDirectory)
}