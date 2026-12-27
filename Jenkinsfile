// CI/CD of the web page on Jenkins (job "algofun-web", Pipeline script from SCM, branch master). Not in use: the page is
// deployed with deploy/deploy.sh.
// Runs as the jenkins user on the machine it deploys to; deploy/install.sh does the install and goes back to the
// previous release if the new one does not answer. The desktop app is released by .github/workflows/release.yml.
// What the machine needs once: docs/PLAN.md, "发布网页版".
pipeline {
    agent any

    options {
        disableConcurrentBuilds()
        buildDiscarder(logRotator(numToKeepStr: '20'))
        timeout(time: 30, unit: 'MINUTES')
    }

    // Jenkins checks master every 5 minutes and builds only a new commit. githubPush() makes that immediate once the
    // repository has a webhook. Triggers take effect after the job has run once.
    triggers {
        githubPush()
        pollSCM('H/5 * * * *')
    }

    parameters {
        // Off until the page goes live: a build started by a commit uses the default.
        booleanParam(name: 'DEPLOY', defaultValue: false, description: '构建并测试后部署到 https://www.lemontree.asia/algofun/')
    }

    stages {
        stage('Tools') {
            steps {
                // jenkins has no Node on PATH; use the newest nvm install of the machine (same as Next.Photos).
                script {
                    def bins = sh(returnStdout: true, script: '''
                        bins="$HOME/.cargo/bin"
                        command -v node >/dev/null 2>&1 ||
                            bins="$bins:$(ls -d /home/*/.nvm/versions/node/*/bin 2>/dev/null | sort -t/ -k7,7V | tail -1)"
                        echo "$bins"
                    ''').trim()
                    env.PATH = "${bins}:${env.PATH}"
                }
                // The first cargo call installs the version pinned in rust-toolchain.toml.
                sh 'cc --version && node --version && npm --version && cargo --version'
                sh 'rustup target add wasm32-unknown-unknown'
                // Every new toolchain and dependency adds to it.
                sh 'if [ -d target ] && [ "$(du -sm target | cut -f1)" -gt 3000 ]; then rm -rf target; fi'
                sh 'bash deploy/workspace.sh'
            }
        }

        stage('Test') {
            parallel {
                stage('Algorithms') {
                    steps { sh 'cargo test --locked --manifest-path target/web-workspace/Cargo.toml --target-dir target' }
                }
                stage('Web') {
                    steps { sh 'cd web && npm ci --no-audit --no-fund && npm run wasm -- --locked --manifest-path target/web-workspace/Cargo.toml && npm run typecheck && npm test' }
                }
            }
        }

        stage('Build') {
            steps {
                sh 'bash deploy/build.sh artifacts/release'
            }
        }

        stage('Deploy') {
            when { expression { params.DEPLOY } }
            steps {
                sh 'bash artifacts/release/install.sh artifacts/release'
            }
        }
    }

    post {
        always {
            sh 'rm -rf artifacts'
        }
    }
}
