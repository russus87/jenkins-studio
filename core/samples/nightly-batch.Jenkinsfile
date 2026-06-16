pipeline {
    agent { label 'batch' }

    environment {
        DB_URL = 'postgres://db/reports'
    }

    triggers {
        cron('H 1 * * 1-5')
    }

    stages {
        stage('Extract') {
            steps { sh 'python extract.py' }
        }
        stage('Transform') {
            steps { sh 'python transform.py' }
        }
        stage('Load') {
            steps {
                sh 'python load.py --url $DB_URL'
                archiveArtifacts artifacts: 'reports/**'
            }
        }
        stage('Notify') {
            steps { mail to: 'team@acme.io', subject: 'Report pronto' }
        }
    }

    post {
        failure { echo 'batch fallito' }
    }
}
