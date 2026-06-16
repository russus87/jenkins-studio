pipeline {
    agent any

    environment {
        CARGO_TERM_COLOR = 'always'
        RUST_BACKTRACE   = '1'
    }

    triggers {
        cron('@daily')
        upstream(upstreamProjects: 'shared-lib', threshold: hudson.model.Result.SUCCESS)
    }

    options {
        timeout(time: 30, unit: 'MINUTES')
    }

    stages {
        stage('Fetch') {
            steps { sh 'cargo fetch' }
        }
        stage('Check') {
            parallel {
                stage('Fmt') {
                    steps { sh 'cargo fmt --check' }
                }
                stage('Clippy') {
                    steps { sh 'cargo clippy -- -D warnings' }
                }
            }
        }
        stage('Test') {
            steps { sh 'cargo test --all' }
        }
        stage('Release') {
            when { tag 'v*' }
            steps {
                sh 'cargo build --release'
                archiveArtifacts artifacts: 'target/release/app'
            }
        }
    }

    post {
        always  { echo 'fine' }
        failure { echo 'rust ko' }
    }
}
