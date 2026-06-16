pipeline {
    agent { label 'linux && nodejs' }

    environment {
        APP        = 'web-app'
        REGISTRY   = 'ghcr.io/acme'
        NODE_ENV   = 'production'
    }

    triggers {
        cron('H H(2-4) * * *')
        pollSCM('H/5 * * * *')
        githubPush()
    }

    options {
        timestamps()
        disableConcurrentBuilds()
        buildDiscarder(logRotator(numToKeepStr: '30'))
    }

    parameters {
        booleanParam(name: 'DEPLOY', defaultValue: false)
        choice(name: 'TARGET', choices: ['staging', 'prod'])
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
                sh 'node --version'
            }
        }
        stage('Install') {
            steps {
                sh 'npm ci'
            }
        }
        stage('Quality') {
            parallel {
                stage('Lint') {
                    steps { sh 'npm run lint' }
                }
                stage('Unit') {
                    steps { sh 'npm run test:unit' }
                }
                stage('Types') {
                    steps { sh 'npm run typecheck' }
                }
            }
        }
        stage('Build') {
            steps {
                sh 'npm run build'
                archiveArtifacts artifacts: 'dist/**'
            }
        }
        stage('Docker') {
            when { branch 'main' }
            steps {
                sh 'docker build -t $REGISTRY/$APP:$BUILD_NUMBER .'
                sh 'docker push $REGISTRY/$APP:$BUILD_NUMBER'
            }
        }
        stage('Deploy') {
            when { expression { return params.DEPLOY } }
            steps {
                sh './deploy.sh $TARGET'
            }
        }
    }

    post {
        always  { junit 'reports/junit.xml' }
        success { echo 'Tutto verde ✔' }
        failure { echo 'Build rotta ✘' }
    }
}
